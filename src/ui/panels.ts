import type {App} from '../app'
import {built, time, length, type Kind, type Building, type Job, type Goods, type Town, type Squad, type Fort} from '../state'
import {action,art,can,cost,describe,escape,goodIcon,goods,iconBtn,svg,symbol} from './icons'
import {lineTool} from './field'
import type {Panel} from './settings'

const descriptions:Record<Kind,string>={
  castle:'Sitz deiner Wache. Das Tor hält feindliche Trupps auf.',
  market:'Träger liefern Waren hier ab. Am Markt kannst du Vorräte gegen Taler tauschen.',
  smithy:'Schaltet Bögen, Schilde, Kettenhemden und Rammböcke frei.',
  tower:'Schießt selbsttätig auf Feinde in 9,5 m Reichweite.',
  farm:'Erntet Korn. Fruchtbarer Boden spart ein Drittel der Arbeitszeit.',
  mill:'Mahlt eine Lieferung Korn zu zwei Säcken Mehl.',
  bakery:'Backt aus einem Sack Mehl vier Brote für Dorf und Wache.',
  house:'Schafft Platz für vier weitere Bewohner.',
  woodcutter:'Liefert vier Stämme pro Fuhre. In Waldnähe geht das Fällen schneller.',
  quarry:'Liefert vier Steine. Ein nahes Vorkommen verkürzt die Arbeitszeit.',
  mine:'Liefert zwei Eisen. Eine Erzader im Umkreis von 7 m ist nötig.',
}
const roleText:Record<Job,string>={
  spear:'Drei Nahkämpfer halten die Front.',
  bow:'Drei Schützen mit 8 m Grundreichweite. Ein Hügel hilft, Wald schützt das Ziel.',
  ram:'Belagerungsgerät mit drei Mann. Besonders wirksam gegen Mauern und Burgen.',
  shield:'Schützt den nächsten Trupp besonders vor Pfeilen. Speerträger werden zuerst ausgerüstet.',
  mail:'Drei Punkte weniger Schaden je Treffer. Die zusätzliche Last verringert das Marschtempo.',
  keep:'Verstärkt die Burg um 140 Punkte und erhöht die Reichweite der Schützen von 10 auf 14 m.',
  infirmary:'Verwundete kehren nach 32 statt 62 Sekunden zurück. Schnellere Heilung am Burgtor.',
  repair:'Gibt der Burg bis zu 90 Lebenspunkte zurück.',
}
const short:Record<Job,string>={spear:'Speere',bow:'Bögen',ram:'Rammbock',shield:'Schilde',mail:'Kettenhemden',keep:'Wehrgang',infirmary:'Lazarett',repair:'Reparatur'}
export const forts:Record<Fort,string>={timber:'Palisade',stone:'Steinmauer',gate:'Torhaus'}
const fortText:Record<Fort,string>={timber:'1 Holz je 2 m',stone:'2 Stein je 2 m',gate:'3 Holz · 2 Stein'}
export const names:Record<Panel,string>={
  build:'Gebäude',paths:'Wegebau',trade:'Markt',army:'Garnison',castle:'Burg & Wehrbau',ledger:'Vorräte',
  site:'Betrieb',wall:'Wehrbau',squads:'Truppbefehle',goal:'Die Grenzwacht',journal:'Chronik',pact:'Handelspakt',
}
export const jobName=(a:App,j:Job)=>a.catalog.orders.find(o=>o.job===j)!.name
export const buildingName=(a:App,k:Kind)=>k==='castle'?'Burg Auenwacht':k==='market'?'Marktplatz':a.catalog.plans.find(p=>p.kind===k)!.name
export function meter(n:number,c='') {return `<span class="meter ${c}"><i style="width:${Math.max(0,Math.min(100,n*100))}%"></i></span>`}
function title(text:string,before=''){
  return `<header class="panel-top">${before}<h2>${escape(text)}</h2>${iconBtn('close','Schließen','close','tiny')}</header>`
}
function tip(txt:string){return `<p class="hint">${txt}</p>`}
const sub=(t:string)=>`<h3>${t}</h3>`
const button=(act:string,t:string,accent=false,disabled=false,explanation='')=>action(act,t,t,'choice'+(accent?' primary':''),disabled,explanation)
function tab(a:App,p:Panel,label:string) {
  return action('panel:'+p,label,label,'tab'+(a.panel===p?' active':''),false,'')
}
function has(t:Town,k:Kind){return t.buildings.some(b=>b&&b.kind===k&&built(b))}
function mine(t:Town,k:Kind){return t.buildings.findIndex(b=>b&&b.kind===k)}

function plans(a:App) {
  const town=a.town
  const items=a.catalog.plans.map(p=>{
    const placed=p.kind==='smithy'&&mine(town,p.kind)>=0
    const actionId=placed?'site:'+mine(town,p.kind):'tool:'+p.kind
    let blocked=''
    if(!can(p.price,town.stock))blocked='Material fehlt'
    else if(town.homes<=town.residents&&p.kind!=='house')blocked='Wohnraum fehlt'
    const why=placed?'Zeigt die vorhandene Schmiede.':descriptions[p.kind]+' · '+describe(p.price)
    const hint=p.kind==='house'?'+4 Wohnplätze':p.kind==='tower'?'Schützt das Umland':p.kind==='smithy'?'Waffen & Rüstung':p.kind==='mine'?'Erzader nötig':p.input!==null?goods[p.input]+' → '+goods[p.output!]:p.batch+' '+goods[p.output!]+' pro Fuhre'
    const info=placed?'<small>Zur Schmiede</small>':cost(p.price,town.stock)
    return action(actionId,p.name,`${art(p.kind)}<span><b>${p.name}</b><small>${placed?'Bereits vergeben':blocked||hint}</small>${info}</span>`,'item',!placed&&!!blocked,why)
  })
  return title('Gebäude',symbol(8))+tip('Wähle ein Gebäude und setze es auf eine freie Fläche. Der Weg zum Markt entsteht automatisch.')+
    `<div class="build-grid">${items.join('')}</div>`+
    `<div class="foot"><span>${goodIcon(7)}${town.homes-town.residents} freie Wohnplätze</span>${button('panel:castle','Mauern & Tore')}</div>`
}
function workState(b:Building,a:App) {
  const p=a.catalog.plans.find(p=>p.kind===b.kind)
  if(!b.travel)return 'Kein Zugang zum Markt'
  if(!b.on)return 'Arbeit angehalten'
  if(b.phase==='waiting'&&p?.input!=null&&a.town.stock[p.input]===0)return 'Wartet auf '+goods[p.input]
  if((b.phase==='waiting'||b.phase==='delivering')&&p?.output!=null&&a.town.stock[p.output]+p.batch>a.catalog.limit)return 'Lager voll'
  return {arriving:'Baumaterial unterwegs',building:'Im Bau',waiting:'Wartet am Markt',returning:'Auf dem Rückweg',working:'In Arbeit',delivering:'Liefert zum Markt',ready:'In Betrieb'}[b.phase]
}
function site(a:App){
  const sel=a.selected
  if(sel?.type!=='building')return''
  const t=a.state.towns[sel.side],b=t.buildings[sel.index]
  if(!b)return''
  const k=b.kind,enemy=sel.side!==a.side
  const name=enemy?(k==='castle'?'Gegenburg':'Fremdes Gebäude'):buildingName(a,k)
  let html=title(name,art(k))
  if(enemy)return html+tip(k==='castle'?'Die Burg des Gegners hält noch '+t.castle+' Punkte. Wähle Trupps aus und klicke mit rechts auf ihr Tor.':'Dieses Gebäude gehört deinem Gegner.')+button('panel:army','Zur eigenen Wache')
  html+=tip(descriptions[k])
  const plan=a.catalog.plans.find(p=>p.kind===k)
  if(!plan)return html+button('panel:'+(k==='castle'?'castle':'trade'),'Öffnen',true)
  html+=`<div class="spread"><b>${workState(b,a)}</b><span>${b.left>1?time(b.left):''}</span></div>`
  if(b.phase!=='ready')html+=meter(b.phase==='waiting'?0:1-b.left/b.duration)
  if(plan.output!==null){
    const sec=Math.round((plan.work*(b.rich?2/3:1)+b.travel*2)/10)
    html+=`<div class="detail">${b.rich?'<strong>Standortbonus · kürzere Arbeitszeit</strong>':''}
    <span>Ertrag pro Umlauf <b>${plan.batch} ${goods[plan.output]}</b></span>
    <span>Lieferweg <b>${length(b.path).toFixed(1).replace('.',',')} m · ${time(b.travel)}</b></span>
    <span>Umlauf bei voller Versorgung <b>ca. ${sec} s</b></span>
    <span>Bisher geliefert <b>${b.made} ${goods[plan.output]}</b></span></div>`
  }
  if(k==='tower')html+=tip(`Turmzustand · ${b.hp} / 120`)
  if(k==='smithy'&&built(b))html+=button('panel:army','Ausrüstung schmieden',true)
  if(k==='house'&&built(b))html+=tip(`${t.residents} von ${t.homes} Wohnplätzen belegt.`)
  if(!b.travel)html+=tip('Öffne eine Lücke oder setze ein Tor in die Mauer, damit der Träger wieder zum Markt kommt.')
  html+='<div class="row">'+(plan.output!==null&&built(b)?button('toggle:'+sel.index,b.on?'Anhalten':'Fortsetzen')+button('pave:'+sel.index,'Pflastern',true,!b.travel):'')+
    button('demolish:'+sel.index,built(b)?'Abreißen':'Stornieren')+'</div>'
  return html
}
function queue(a:App){
  const q=a.town.queue
  if(!q.length)return''
  return `<div class="queue"><div class="spread"><b>In Arbeit · ${jobName(a,q[0].job)}</b><span>${time(q[0].left)}</span></div>
    ${meter(1-q[0].left/q[0].duration)}
    <div class="row">${q.map((v,i)=>action('cancel:'+i,'Stornieren · '+short[v.job],short[v.job]+svg('close'),'chip')).join('')}</div>
  </div>`
}
function recruit(a:App,job:Job){
  const t=a.town,o=a.catalog.orders.find(o=>o.job===job)!
  const units=a.units
  const count=(j:Job)=>t.queue.filter(q=>q.job===j).length
  const pending=count('spear')+count('bow')+count('ram')
  let reason=''
  if(o.forge&&!has(t,'smithy'))reason='Schmiede nötig'
  else if(['spear','bow','ram'].includes(job)){
    if(t.residents+3>t.homes)reason='3 Wohnplätze nötig'
    else if(units.length+pending>=a.catalog.maxArmy)reason='Garnison voll'
  }else if(job==='keep'&&(t.keep||count(job))||job==='infirmary'&&(t.infirmary||count(job)))reason=count(job)?'Beauftragt':'Ausgebaut'
  else if(job==='repair'&&(t.castle>=(t.keep?340:200)||count('repair')))reason=count('repair')?'In Arbeit':'Tor intakt'
  else if((job==='shield'||job==='mail')&&units.filter(u=>u[job]).length+count(job)>=units.length+pending)reason='Alle versorgt'
  if(!reason&&!can(o.price,t.stock))reason='Material fehlt'
  if(!reason&&t.queue.length>=5)reason='Aufträge voll'
  const img=job==='keep'||job==='repair'?symbol(12):job==='infirmary'?art('house'):job==='ram'?art('timber'):symbol(job==='shield'?11:job==='spear'||job==='mail'?7:8)
  return action('job:'+job,o.name,`${img}<span><b>${o.name}</b><small>${reason||time(o.duration)+(job==='bow'||job==='ram'||job==='spear'?' · 3 Bewohner':'')}</small>${cost(o.price,t.stock)}</span>`,
    'item order',!!reason,roleText[job]+' · '+describe(o.price))
}
function army(a:App){
  return title('Garnison',symbol(7))+
    `<div class="spread"><b>${a.units.length} / ${a.catalog.maxArmy} Trupps</b><span>${a.town.homes-a.town.residents} Wohnplätze frei</span></div>`+
    `<div class="army-list">${a.units.map(u=>unitButton(a,u)).join('')}</div>`+
    `<div class="row">${button('troops','Alle wählen',true)}${button('go:home','Burgtor')}${a.state.mode!=='duel'?button('horn','Angriff auslösen',false,a.state.raid||a.town.envoy>0):''}</div>`+
    sub('Verstärkung & Ausrüstung')+
    `<div class="build-grid">${(['spear','bow','ram','shield','mail'] as Job[]).map(j=>recruit(a,j)).join('')}`+
    (!has(a.town,'smithy')?action(mine(a.town,'smithy')===-1?'tool:smithy':'site:'+mine(a.town,'smithy'),'Zur Schmiede',art('smithy')+'<span><b>Schmiede</b><small>Für Bögen und Rüstung</small></span>','item'):'')+'</div>'+queue(a)
}
function unitButton(a:App,u:Squad){
  const text=jobName(a,u.kind)
  return action('unit:'+u.id,'Trupp '+u.id+' · '+text,`<b>${text}</b><small>${u.wounded?'Verwundet · '+time(u.wounded):'№ '+u.id+(u.shield?' · Schild':'')+(u.mail?' · Kette':'')}</small>${meter(u.hp/(u.kind==='ram'?150:120),'life')}`,'army-entry',!u.hp)
}
function commands(a:App){
  const selected=a.units.filter(u=>a.ids.includes(u.id))
  const form=selected[0]?.formation
  const single=selected.length===1
  const main=selected[0]
  if(!main)return title('Trupps')+tip('Die Wache erholt sich am Burgtor.')+button('panel:army','Zur Garnison')
  return title(single?jobName(a,main.kind):selected.length+' Trupps',symbol(11))+
    (single?`<div class="spread"><b>Trupp ${main.id}${main.shield?' · Schild':''}${main.mail?' · Kettenhemd':''}</b><span>${main.hp} / ${main.kind==='ram'?150:120}</span></div>${meter(main.hp/(main.kind==='ram'?150:120),'life')}`:'')+
    `<div class="row forms">${(['line','shield','wedge'] as const).map((f,i)=>action('form:'+f,['Linie','Schildwall','Keil'][i],`<em class="form form-${i}"><i></i><i></i><i></i></em>${['Linie','Schildwall','Keil'][i]}`,'choice '+(form===f?'lit':''),false,['Ausgewogenes Tempo','Weniger Schaden, langsamer','Schneller und offensiver, leichter zu treffen'][i])).join('')}</div>`+
    `<div class="row">${button('hold','Halten')}${button('retreat','Rückzug')}${button('attack','Burg angreifen',true)}</div>`+
    tip('Rechtsklick oder Tippen zum Bewegen. Feind, Turm oder Mauer als Ziel wählen. Umschalt fügt Trupps hinzu.')+
    `<div class="row">${button('troops','Alle wählen')}${button('go:enemy','Gegner zeigen')}${button('panel:army','Garnison')}</div>`
}
function fortifications(a:App){
  const t=a.town,max=t.keep?340:200
  return title('Burg & Wehrbau',symbol(12))+
    `<div class="spread"><b>Burgtor</b><span>${t.castle} / ${max}</span></div>${meter(t.castle/max,'life')}`+
    `<div class="build-grid">${(['timber','stone','gate'] as Fort[]).map(k=>action('tool:'+k,forts[k],`${art(k)}<span><b>${forts[k]}</b><small>${fortText[k]}</small></span>`,'item',false,'Ziehe einen Abschnitt auf der Karte.')).join('')}</div>`+
    tip('Ziehe Mauern von Punkt zu Punkt. Lass für das Tor eine Lücke von 1,4 bis 4,5 m. Eigene Leute kommen immer durch.')+
    `<div class="build-grid">${(['keep','infirmary','repair'] as Job[]).map(j=>recruit(a,j)).join('')}</div>`+
    `<div class="row">${button('tool:tower','Wachturm bauen',true)}${button('go:home','Burg zeigen')}${button('panel:army','Zur Wache')}</div>`+queue(a)
}
function wall(a:App){
  const sel=a.selected
  if(sel?.type!=='wall')return''
  const w=a.state.towns[sel.side].walls.find(t=>t.id===sel.id)
  if(!w)return''
  const gate=w.kind==='gate'
  return title(forts[w.kind],art(w.kind))+tip(`${w.hp} Punkte Haltbarkeit${gate?' · '+(w.open?'Alle dürfen passieren':'Für Gegner gesperrt'):''}`)+
    (sel.side===a.side?`<div class="row">${gate?button('open:'+w.id,w.open?'Tor schließen':'Tor öffnen'):''}${button('remove:'+w.id,'Abreißen')}${button('panel:castle','Wehrbau')}</div>`:tip('Wähle deine Trupps und klicke mit rechts auf den Abschnitt, um ihn anzugreifen.'))
}
function paths(a:App){
  const t=a.town
  return title('Wegebau',symbol(9))+tip('Pflaster spart auf diesem Weg ein Drittel der Laufzeit. Geteilte Abschnitte werden nur einmal bezahlt.')+
    `<div class="row">${button('tool:road','Weg ziehen · 1 Stein je 3 m',true)}</div>`+
    sub('Wege zum Markt')+`<div class="route-list">${t.buildings.map((b,i)=>{
      if(!b||!built(b)||b.kind==='market'||b.kind==='castle'||b.kind==='house')return''
      return action('site:'+i,buildingName(a,b.kind),art(b.kind)+'<span>'+buildingName(a,b.kind)+'</span>','route')+
        `<small>${b.travel?time(b.travel):'Blockiert'}</small>`+button('pave:'+i,'Pflastern',false,!b.travel)
    }).join('')}</div>`
}
function contract(a:App){
  const t=a.town,p=a.catalog.pact[t.seals]
  if(!p)return tip('Der Rat hat alle drei Siegel erteilt.')
  return sub('Handelspakt · '+t.seals+' von 3 Siegeln')+
    (t.envoy?tip('Der Gesandte ist unterwegs · '+time(t.envoy))+meter(1-t.envoy/300):
      `<div class="spread">${cost(p,t.stock)}${button('envoy','Lieferung senden',true,!can(p,t.stock)||a.state.raid)}</div>`)+
    tip('Für jede Lieferung erhältst du ein Siegel. Drei Siegel beenden die Fehde. Während eines Angriffs ruht der Handelspakt.')
}
function trade(a:App){
  return title('Markt',symbol(10))+(a.state.mode==='campaign'?contract(a):'')+
    sub('Tauschhandel')+`<div class="exchange">${a.catalog.trades.map((d,i)=>action('trade:'+i,describe(d.price)+' gegen '+describe(d.reward),cost(d.price,a.town.stock)+svg('arrow')+cost(d.reward),'deal',!can(d.price,a.town.stock))).join('')}</div>`+
    `<div class="row">${button('panel:ledger','Alle Vorräte')}${button('go:market','Zum Marktplatz')}</div>`
}
function ledger(a:App,log=false){
  const t=a.town
  const head=title(log?'Chronik':'Vorräte',symbol(14))+`<div class="row tabs">${tab(a,'ledger','Waren')}${tab(a,'journal','Chronik')}${tab(a,'goal','Spielziel')}</div>`
  if(log)return head+`<div class="records">${[...a.state.log].reverse().filter(e=>e.side===2||e.side===a.side).map(e=>`<p><small>${time(e.tick)}</small>${escape(e.text)}</p>`).join('')}</div>`
  return head+`<table><thead><tr><th>Ware</th><th>Lager</th><th>Erzeugt</th><th>Verbraucht</th></tr></thead><tbody>${t.stock.map((v,i)=>`<tr><td>${goodIcon(i)}${goods[i]}</td><td>${v}</td><td>${t.produced[i]}</td><td>${t.spent[i]}</td></tr>`).join('')}</tbody></table>`+
    tip(`Je Ware passen ${a.catalog.limit} Stück ins Lager. Dorf und Wache essen zusammen etwa ${Math.ceil((t.residents+a.units.length)/9)} Brot alle 45 Sekunden. Ohne Brot sinken Leistung und Kampfkraft.`)+
    `<div class="row">${button('panel:trade','Zum Markt')}${button('panel:paths','Wege prüfen')}</div>`
}
export function objective(a:App):[string,string,string]{
  const s=a.state,t=a.town,smith=mine(t,'smithy')
  if(s.raid)return ['Angriff '+s.wave,'Die Burg verteidigen','go:raid']
  if(s.mode==='duel')return ['Duell im LAN',s.tick<s.truce?'Aufbauzeit · '+time(s.truce-s.tick):'Die Gegenburg erobern','panel:goal']
  if(s.mode==='free')return ['Freies Spiel','Siedlung erweitern','panel:build']
  if(t.envoy)return ['Handelspakt','Gesandter · '+time(t.envoy),'panel:trade']
  if(t.seals)return ['Handelspakt',t.seals+' von 3 Siegeln','panel:trade']
  if(smith===-1)return ['Die Grenzwacht','Schmiede errichten','tool:smithy']
  if(!built(t.buildings[smith]!))return ['Die Grenzwacht','Schmiede im Bau','site:'+smith]
  if(!a.units.some(u=>u.shield||u.mail)&&!t.queue.some(q=>q.job==='shield'||q.job==='mail'))return ['Die Grenzwacht','Wache ausrüsten','panel:army']
  if(!t.walls.length&&!has(t,'tower'))return ['Die Grenzwacht','Zugang befestigen','panel:castle']
  return ['Die Grenzwacht',s.wave+' von 3 Angriffen abgewehrt','panel:goal']
}
function goals(a:App) {
  const s=a.state
  let body=''
  if(s.mode==='campaign'){
    body=tip('Der Vogt der Gegenburg fordert Zoll. Gewinne mit einem Handelspakt, überstehe drei Angriffe oder erobere seine Burg.')+
      sub('Die Wacht · '+(s.wave-Number(s.raid))+' von 3 Angriffen')+
      tip(s.raid?'Feindliche Trupps im Tal!':s.next_wave?'Der nächste Angriff beginnt in '+time(s.next_wave-s.tick)+'.':'Dein erster Befehl startet die vierminütige Aufbauzeit.')+
      `<div class="row">${button('panel:army','Garnison')}${button('panel:castle','Wehrbau')}${s.raid?button('go:raid','Zum Angriff',true):button('horn','Angriff vorziehen',false,a.town.envoy>0)}</div>`+
      contract(a)+`<div class="row">${button('panel:trade','Zum Markt')}${button('go:enemy','Gegenburg zeigen')}</div>`
  }else if(s.mode==='free')body=tip('Baue ohne Zeitdruck. Die Gegenburg bleibt friedlich, bis du mit dem Horn einen Angriff auslöst oder selbst ausrückst.')+
    `<div class="row">${button('panel:build','Bauen')}${button('horn','Angriff auslösen',true,s.raid)}</div>`
  else body=tip('Die Partie endet, sobald ein Burgtor gefallen ist. Wähle deine Trupps, bestimme ihre Formation und gib Ziele per Rechtsklick oder Tippen vor.')+
    tip('Das Spiel pausiert automatisch, wenn einer von euch die Verbindung verliert. Nach der Rückkehr geht es weiter.')+
    `<div class="row">${button('go:enemy','Gegenburg zeigen',true)}${button('surrender','Aufgeben')}</div>`
  return title(s.mode==='campaign'?'Die Grenzwacht':s.mode==='duel'?'Duell im LAN':'Freies Spiel',symbol(13))+body
}
export function panel(a:App) {
  switch(a.panel){
    case 'build':return plans(a)
    case 'paths':return paths(a)
    case 'trade':case 'pact':return trade(a)
    case 'army':return army(a)
    case 'castle':return fortifications(a)
    case 'site':return site(a)
    case 'wall':return wall(a)
    case 'ledger':return ledger(a)
    case 'journal':return ledger(a,true)
    case 'goal':return goals(a)
    case 'squads':return commands(a)
    default:return ''
  }
}
export function toolInfo(a:App) {
  const t=a.tool
  if(!t)return ''
  let name='',info='',price:Goods=[]
  if(lineTool(t)){
    name=t==='road'?'Pflasterweg':forts[t as Fort]
    info=(a.from?'Endpunkt setzen':'Anfangspunkt setzen oder ziehen')+' · '+(t==='road'?'1 Stein je 3 m':fortText[t as Fort])
  } else {
    const p=a.catalog.plans.find(p=>p.kind===t)!
    name=p.name;info='Freie Fläche wählen';price=p.price
  }
  return `${art(t)}<span><b>${name}</b><small>${info}</small></span>${cost(price,a.town.stock)}${iconBtn('close','Abbrechen','close')}`
}
