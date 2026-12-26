// Vulkan-Schicht: schreibt je Bild auf, welcher Durchgang was lädt, speichert und auflöst. Läuft mit jedem Godot, auch dem unveränderten.
// Bauen und Starten: siehe ../werkzeug/durchgaenge.  DURCHGAENGE=Datei: dorthin.  Es zählt nur Bilder, die mehrfach geglättet sind oder Tiefe tragen.
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <vulkan/vk_layer.h>
#include <vulkan/vulkan.h>

#define AUS __attribute__((visibility("default")))
#define MAX 65536
typedef struct { uint64_t wer; VkFormat art; int proben; uint32_t b, h; } Bild;
typedef struct { uint64_t wer; int n; VkAttachmentDescription a[8]; int aufloesung[8]; } Pass;
typedef struct { uint64_t wer; int n; uint64_t sicht[8]; } Rahmen;
static Bild bilder[MAX], sichten[MAX];
static Pass paesse[MAX];
static Rahmen rahmen[MAX];
static pthread_mutex_t schloss = PTHREAD_MUTEX_INITIALIZER;
static PFN_vkGetInstanceProcAddr gipa;
static PFN_vkGetDeviceProcAddr gdpa;
static VkInstance instanz;
static VkDevice geraet;
static FILE *aus;
static char *zeilen;
static size_t lang;
static FILE *heft;
static unsigned bildnr, aufrufe, laufend;

#define NAECHSTE(f) ((PFN_##f)gdpa(geraet, #f))
// Offene Streuung. Gelöschtes bleibt als Platz stehen und wird überschrieben, wenn derselbe Griff wiederkommt.
#define PLATZ(t) static t *platz_##t(t *l, uint64_t w) { size_t i = (w * 0x9E3779B97F4A7C15ull) >> 48; while (l[i].wer && l[i].wer != w) i = (i + 1) % MAX; l[i].wer = w; return &l[i]; }
PLATZ(Bild)
PLATZ(Pass)
PLATZ(Rahmen)

static int breit(VkFormat f) {
	switch (f) {
		case VK_FORMAT_R16G16B16A16_SFLOAT: return 8;
		case VK_FORMAT_R8_UNORM: case VK_FORMAT_S8_UINT: return 1;
		case VK_FORMAT_D16_UNORM: case VK_FORMAT_R16_SFLOAT: case VK_FORMAT_R8G8_UNORM: return 2;
		default: return 4;
	}
}
static double mb(const Bild *b) { return (double)b->b * b->h * b->proben * breit(b->art) / 1e6; }
static int tiefe(VkFormat f) { return f >= VK_FORMAT_D16_UNORM && f <= VK_FORMAT_D32_SFLOAT_S8_UINT; }

static VKAPI_ATTR VkResult VKAPI_CALL CreateImage(VkDevice d, const VkImageCreateInfo *c, const VkAllocationCallbacks *a, VkImage *o) {
	VkResult r = NAECHSTE(vkCreateImage)(d, c, a, o);
	if (r == VK_SUCCESS) {
		pthread_mutex_lock(&schloss);
		*platz_Bild(bilder, (uint64_t)*o) = (Bild){ (uint64_t)*o, c->format, c->samples, c->extent.width, c->extent.height };
		pthread_mutex_unlock(&schloss);
	}
	return r;
}
static VKAPI_ATTR VkResult VKAPI_CALL CreateImageView(VkDevice d, const VkImageViewCreateInfo *c, const VkAllocationCallbacks *a, VkImageView *o) {
	VkResult r = NAECHSTE(vkCreateImageView)(d, c, a, o);
	if (r == VK_SUCCESS) {
		pthread_mutex_lock(&schloss);
		Bild b = *platz_Bild(bilder, (uint64_t)c->image);
		b.wer = (uint64_t)*o;
		b.b >>= c->subresourceRange.baseMipLevel, b.h >>= c->subresourceRange.baseMipLevel;
		*platz_Bild(sichten, b.wer) = b;
		pthread_mutex_unlock(&schloss);
	}
	return r;
}
static VKAPI_ATTR VkResult VKAPI_CALL CreateFramebuffer(VkDevice d, const VkFramebufferCreateInfo *c, const VkAllocationCallbacks *a, VkFramebuffer *o) {
	VkResult r = NAECHSTE(vkCreateFramebuffer)(d, c, a, o);
	if (r == VK_SUCCESS) {
		pthread_mutex_lock(&schloss);
		Rahmen *f = platz_Rahmen(rahmen, (uint64_t)*o);
		f->n = c->attachmentCount < 8 ? c->attachmentCount : 8;
		for (int i = 0; i < f->n; i++) f->sicht[i] = (uint64_t)c->pAttachments[i];
		pthread_mutex_unlock(&schloss);
	}
	return r;
}
static VKAPI_ATTR VkResult VKAPI_CALL CreateRenderPass(VkDevice d, const VkRenderPassCreateInfo *c, const VkAllocationCallbacks *a, VkRenderPass *o) {
	VkResult r = NAECHSTE(vkCreateRenderPass)(d, c, a, o);
	if (r == VK_SUCCESS) {
		pthread_mutex_lock(&schloss);
		Pass *p = platz_Pass(paesse, (uint64_t)*o);
		p->n = c->attachmentCount < 8 ? c->attachmentCount : 8;
		memcpy(p->a, c->pAttachments, p->n * sizeof *p->a);
		memset(p->aufloesung, 0, sizeof p->aufloesung);
		for (uint32_t s = 0; s < c->subpassCount; s++)
			for (uint32_t i = 0; c->pSubpasses[s].pResolveAttachments && i < c->pSubpasses[s].colorAttachmentCount; i++)
				if (c->pSubpasses[s].pResolveAttachments[i].attachment < 8) p->aufloesung[c->pSubpasses[s].pResolveAttachments[i].attachment] = 1;
		pthread_mutex_unlock(&schloss);
	}
	return r;
}
static VKAPI_ATTR VkResult VKAPI_CALL CreateRenderPass2(VkDevice d, const VkRenderPassCreateInfo2 *c, const VkAllocationCallbacks *a, VkRenderPass *o) {
	VkResult r = NAECHSTE(vkCreateRenderPass2KHR)(d, c, a, o);
	if (r == VK_SUCCESS) {
		pthread_mutex_lock(&schloss);
		Pass *p = platz_Pass(paesse, (uint64_t)*o);
		p->n = c->attachmentCount < 8 ? c->attachmentCount : 8;
		memset(p->aufloesung, 0, sizeof p->aufloesung);
		for (int i = 0; i < p->n; i++) p->a[i].loadOp = c->pAttachments[i].loadOp, p->a[i].storeOp = c->pAttachments[i].storeOp;
		for (uint32_t s = 0; s < c->subpassCount; s++)
			for (uint32_t i = 0; c->pSubpasses[s].pResolveAttachments && i < c->pSubpasses[s].colorAttachmentCount; i++)
				if (c->pSubpasses[s].pResolveAttachments[i].attachment < 8) p->aufloesung[c->pSubpasses[s].pResolveAttachments[i].attachment] = 1;
		pthread_mutex_unlock(&schloss);
	}
	return r;
}
static VKAPI_ATTR void VKAPI_CALL CmdBeginRenderPass(VkCommandBuffer k, const VkRenderPassBeginInfo *b, VkSubpassContents w) {
	pthread_mutex_lock(&schloss);
	Pass *p = platz_Pass(paesse, (uint64_t)b->renderPass);
	Rahmen *f = platz_Rahmen(rahmen, (uint64_t)b->framebuffer);
	laufend = 0;
	for (int i = 0; i < p->n && i < f->n; i++) {
		Bild *s = platz_Bild(sichten, f->sicht[i]);
		laufend |= s->proben > 1 || tiefe(s->art);
	}
	aufrufe = 0;
	if (laufend) {
		Bild *s = platz_Bild(sichten, f->sicht[0]);
		fprintf(heft, "Durchgang %ux%u", s->b, s->h);
		for (int i = 0; i < p->n && i < f->n; i++) {
			s = platz_Bild(sichten, f->sicht[i]);
			int l = p->a[i].loadOp == VK_ATTACHMENT_LOAD_OP_LOAD, sp = p->a[i].storeOp == VK_ATTACHMENT_STORE_OP_STORE;
			if (p->aufloesung[i]) fprintf(heft, " | löst auf nach %dx, schreibt %.1f", s->proben, mb(s));
			else fprintf(heft, " | %s %dx, lädt %.1f, speichert %.1f", tiefe(s->art) ? "Tiefe" : "Farbe", s->proben, l * mb(s), sp * mb(s));
		}
	}
	pthread_mutex_unlock(&schloss);
	NAECHSTE(vkCmdBeginRenderPass)(k, b, w);
}
static VKAPI_ATTR void VKAPI_CALL CmdEndRenderPass(VkCommandBuffer k) {
	pthread_mutex_lock(&schloss);
	if (laufend) fprintf(heft, " | %u Zeichenaufrufe\n", aufrufe);
	laufend = 0;
	pthread_mutex_unlock(&schloss);
	NAECHSTE(vkCmdEndRenderPass)(k);
}
static VKAPI_ATTR void VKAPI_CALL CmdDrawIndexed(VkCommandBuffer k, uint32_t a, uint32_t b, uint32_t c, int32_t d, uint32_t e) {
	aufrufe++;
	NAECHSTE(vkCmdDrawIndexed)(k, a, b, c, d, e);
}
static VKAPI_ATTR void VKAPI_CALL CmdResolveImage(VkCommandBuffer k, VkImage v, VkImageLayout vl, VkImage n, VkImageLayout nl, uint32_t z, const VkImageResolve *g) {
	pthread_mutex_lock(&schloss);
	Bild *s = platz_Bild(bilder, (uint64_t)v), *t = platz_Bild(bilder, (uint64_t)n);
	fprintf(heft, "Auflösen %ux%u | Farbe %dx, lädt %.1f, speichert 0.0 | schreibt %.1f\n", s->b, s->h, s->proben, mb(s), mb(t));
	pthread_mutex_unlock(&schloss);
	NAECHSTE(vkCmdResolveImage)(k, v, vl, n, nl, z, g);
}
static VKAPI_ATTR VkResult VKAPI_CALL QueuePresent(VkQueue q, const VkPresentInfoKHR *i) {
	pthread_mutex_lock(&schloss);
	fclose(heft);
	bildnr++;
	if (aus) fprintf(aus, "BILD %u\n%s", bildnr, zeilen), fflush(aus);
	free(zeilen);
	heft = open_memstream(&zeilen, &lang);
	pthread_mutex_unlock(&schloss);
	return NAECHSTE(vkQueuePresentKHR)(q, i);
}

static VKAPI_ATTR VkResult VKAPI_CALL CreateInstance(const VkInstanceCreateInfo *c, const VkAllocationCallbacks *a, VkInstance *o) {
	VkLayerInstanceCreateInfo *l = (void *)c->pNext;
	while (l && !(l->sType == VK_STRUCTURE_TYPE_LOADER_INSTANCE_CREATE_INFO && l->function == VK_LAYER_LINK_INFO)) l = (void *)l->pNext;
	if (!l) return VK_ERROR_INITIALIZATION_FAILED;
	gipa = l->u.pLayerInfo->pfnNextGetInstanceProcAddr;
	l->u.pLayerInfo = l->u.pLayerInfo->pNext;
	VkResult r = ((PFN_vkCreateInstance)gipa(NULL, "vkCreateInstance"))(c, a, o);
	instanz = *o;
	return r;
}
static VKAPI_ATTR VkResult VKAPI_CALL CreateDevice(VkPhysicalDevice p, const VkDeviceCreateInfo *c, const VkAllocationCallbacks *a, VkDevice *o) {
	VkLayerDeviceCreateInfo *l = (void *)c->pNext;
	while (l && !(l->sType == VK_STRUCTURE_TYPE_LOADER_DEVICE_CREATE_INFO && l->function == VK_LAYER_LINK_INFO)) l = (void *)l->pNext;
	if (!l) return VK_ERROR_INITIALIZATION_FAILED;
	gdpa = l->u.pLayerInfo->pfnNextGetDeviceProcAddr;
	l->u.pLayerInfo = l->u.pLayerInfo->pNext;
	VkResult r = ((PFN_vkCreateDevice)gipa(instanz, "vkCreateDevice"))(p, c, a, o);
	geraet = *o;
	aus = fopen(getenv("DURCHGAENGE") ? getenv("DURCHGAENGE") : "/dev/stderr", "w");
	heft = open_memstream(&zeilen, &lang);
	return r;
}
#define NIMM(n, f) if (!strcmp(name, n)) return (PFN_vkVoidFunction)f;
static PFN_vkVoidFunction eigene(const char *name) {
	NIMM("vkCreateDevice", CreateDevice)
	NIMM("vkCreateImage", CreateImage)
	NIMM("vkCreateImageView", CreateImageView)
	NIMM("vkCreateFramebuffer", CreateFramebuffer)
	NIMM("vkCreateRenderPass", CreateRenderPass)
	NIMM("vkCreateRenderPass2KHR", CreateRenderPass2)
	NIMM("vkCmdBeginRenderPass", CmdBeginRenderPass)
	NIMM("vkCmdEndRenderPass", CmdEndRenderPass)
	NIMM("vkCmdDrawIndexed", CmdDrawIndexed)
	NIMM("vkCmdResolveImage", CmdResolveImage)
	NIMM("vkQueuePresentKHR", QueuePresent)
	return NULL;
}
AUS VKAPI_ATTR PFN_vkVoidFunction VKAPI_CALL vkGetDeviceProcAddr(VkDevice d, const char *name) {
	PFN_vkVoidFunction f = eigene(name);
	NIMM("vkGetDeviceProcAddr", vkGetDeviceProcAddr)
	return f ? f : gdpa(d, name);
}
AUS VKAPI_ATTR PFN_vkVoidFunction VKAPI_CALL vkGetInstanceProcAddr(VkInstance i, const char *name) {
	PFN_vkVoidFunction f = eigene(name);
	NIMM("vkCreateInstance", CreateInstance)
	NIMM("vkGetInstanceProcAddr", vkGetInstanceProcAddr)
	NIMM("vkGetDeviceProcAddr", vkGetDeviceProcAddr)
	return f ? f : gipa ? gipa(i, name) : NULL;
}
