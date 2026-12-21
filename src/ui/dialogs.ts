import type {App} from '../app'
import {desktop} from '../engine'
import {time, type State, type Land} from '../state'
import {action, escape, iconBtn, rule, svg, symbol, type Sign} from './icons'
import {AUTO,read,SAVE} from './settings'

const releases='https://github.com/mxzinke/auenwacht/releases/latest'
const landNames={aue:'Flussaue',forst:'Königsforst'}
const modeNames={campaign:'Die Grenzwacht',free:'Freies Spiel',duel:'Duell im LAN'}
export const landscapeName=(s:Land)=>landNames[s]
const button=(act:string,t:string,accent=false,icon?:Sign,disabled=false)=>
  action(act,t,(icon?svg(icon):'')+t,'choice'+(accent?' primary':''),disabled,'')
const back=()=>iconBtn('dialog:menu','Zurück','back','tiny')
const title=(t:string,prev=false,canClose=true)=>
  '<header class="dialog-top">'+(prev?back():'<span></span>')+'<h2>'+t+'</h2>'+(canClose?iconBtn('dismiss','Schließen','close','tiny'):'<span></span>')+'</header>'+rule
function option(act:string,t:string,on:boolean){
  return action(act,t,t,'choice'+(on?' lit':''),false,'')
}
function mapChoice(a:App){
  return '<h3>Schauplatz</h3><div class="maps">'+(['aue','forst'] as const).map((l,i)=>
    action('land:'+l,landNames[l],'<i class="map-image '+l+'"></i><b>'+landNames[l]+'</b><small>'+
      (i?'Weite Lichtungen und Waldflanken':'Eine Brücke und zwei Landwege')+'</small>','map-option '+(a.settings.startLand===l?'lit':''),false,'')).join('')+'</div>'
}
function saved(key:string){
  const raw=read(key)
  if(!raw)return ''
  try{
    const s:State=JSON.parse(raw)
    return modeNames[s.mode]+' · '+landNames[s.land]+' · '+time(s.tick)
  } catch{return ''}
}
function menu(a:App) {
  const s=a.settings
  return title('Auenwacht')+
    '<div class="row wide">'+(a.net?button('dialog:match','Partie im LAN',true,'people'):
      button('dialog:new','Neue Partie',true,'mark')+button('dialog:lan','LAN-Duell',false,'people'))+
      button('dialog:help','Spielhilfe',false,'help')+'</div>'+
    (!a.net?'<div class="row wide">'+button('save','Speichern',false,'save')+button('dialog:restore','Laden',false,'reset',!saved(AUTO)&&!saved(SAVE))+'</div>':'')+
    '<h3>Licht</h3><div class="row">'+(['day','dusk','night','cycle'] as const).map((l,i)=>option('light:'+l,['Tag','Abend','Nacht','Wechsel'][i],l===s.light)).join('')+'</div>'+
    '<h3>Grafik</h3><div class="row">'+(['low','normal','high'] as const).map((v,i)=>option('quality:'+v,['Sparsam','Normal','Fein'][i],s.quality===v)).join('')+
    (document.fullscreenEnabled?iconBtn('full','Vollbild','full'):'')+'</div>'+
    '<h3>Ton & Hinweise</h3><div class="row">'+option('sound','Ton '+(s.sound?'an':'aus'),s.sound)+option('music','Musik '+(s.music?'an':'aus'),s.music&&s.sound)+option('tips','Bauhinweise',s.tips)+'</div>'+
    '<div class="row wide">'+button('dismiss','Zurück ins Spiel',true,'play')+'</div>'+
    '<p class="fine">Auenwacht · v0.1.0 · '+(desktop?'Desktop':a.room?'LAN':'WebAssembly')+(a.net?' · Das Duell läuft im Menü weiter.':' · Pause')+'</p>'
}
function fresh(a:App){
  return title('Neue Partie',true)+mapChoice(a)+'<h3>Spielweise</h3><div class="scenarios">'+
    action('start:campaign','Die Grenzwacht',symbol(11)+'<span><b>Die Grenzwacht</b><small>Schließe einen Handelspakt, wehre drei Angriffe ab oder erobere die Gegenburg.</small></span>'+svg('right'),'item',false,'')+
    action('start:free','Freies Spiel',symbol(8)+'<span><b>Freies Spiel</b><small>Starte mit großen Vorräten. Fordere Angriffe an, wann du möchtest.</small></span>'+svg('right'),'item',false,'')+
    action('dialog:lan','Duell im LAN',symbol(12)+'<span><b>Duell im LAN</b><small>Spielt zu zweit im Heimnetz. Wer das gegnerische Burgtor bricht, gewinnt.</small></span>'+svg('right'),'item',false,'')+'</div>'+
    '<p class="fine">Eine neue Partie ersetzt die automatische Sicherung. Dein manuell gespeicherter Stand bleibt erhalten.</p>'
}
function help(){
  return title('Spielhilfe',true)+
    '<div class="guide"><h3>Dein erster Ausbau</h3><p>Setze die Schmiede auf eine freie Wiese, etwa südöstlich vom Markt. Der Bau beginnt, sobald das Material ankommt. Gib dann in der Garnison Schilde in Auftrag. Für mehr Einwohner brauchst du Wohnhäuser.</p>'+
    '<h3>Güter und Wege</h3><p>Ein Kornhof versorgt die Mühle. Die Backstube braucht Mehl, die Wache braucht Brot. Wähle einen Betrieb, um Lieferweg, Reisezeit und Ertrag zu sehen. Pflaster beschleunigt die Träger. Eisenminen brauchen Erz in der Nähe.</p>'+
    '<h3>Burg und Trupps</h3><p>Ziehe eine Mauer oder klicke nacheinander auf Anfang und Ende. Setze zwischen zwei Mauern ein Torhaus. Lass Wege für deine Bewohner frei. Du kannst einen eigenen Mauerabschnitt anwählen und wieder abreißen.</p>'+
    '<p>Wähle die Wache, dann einen Trupp oder „Alle wählen“. Rechtsklick oder Tippen setzt ein Ziel. Schützen profitieren von Höhe, Bäume schützen vor Pfeilen. Ein Rammbock bricht Stein.</p>'+
    '<h3>Steuerung</h3><dl><dt>Verschieben</dt><dd>Ziehen oder WASD</dd><dt>Drehen & neigen</dt><dd>Rechts ziehen oder Q / E</dd><dt>Zoom</dt><dd>Mausrad oder zwei Finger</dd><dt>Mehrfachauswahl</dt><dd>Umschalt + Klick oder Rahmen</dd><dt>Weiterbauen</dt><dd>Umschalt halten</dd><dt>Bereiche</dt><dd>1 bis 6</dd><dt>Pause im Solo</dt><dd>Leertaste</dd><dt>Zurück zur Burg</dt><dd>Pos1</dd><dt>Abbrechen</dt><dd>Esc oder Rechtsklick</dd><dt>Menü ausblenden</dt><dd>H</dd></dl></div>'+
    '<div class="row">'+button('dismiss','Verstanden',true,'check')+'</div>'
}
function lan(a:App) {
  const heading=title('Duell im LAN',true)
  if(a.room)return heading+'<p>Du hast eine lokale Spieladresse geöffnet. Gib den Code des Gastgebers ein.</p><div class="row">'+button('dialog:join','Beitreten',true)+'</div>'
  if(!desktop)return heading+
    '<div class="invite">'+symbol(12)+'<b>Zu zweit im selben Heimnetz</b></div>'+
    '<ol><li>Ein Spieler öffnet Auenwacht auf seinem Mac oder Linux-Rechner und wählt <b>LAN-Duell → Partie eröffnen</b>.</li>'+
    '<li>Der zweite Spieler ruft die angezeigte lokale Adresse im Browser auf und gibt dort den sechsstelligen Code ein.</li>'+
    '<li>Beide spielen sofort gegeneinander. Der erste Rechner übernimmt die Spielleitung.</li></ol>'+
    '<p class="hint">Alternativ enthält der Download einen eigenständigen LAN-Gastgeber für zwei Browser. Nur im vertrauten Heimnetz verwenden. Für die Partie ist kein Internet nötig.</p>'+
    '<div class="row"><a class="choice primary" href="'+releases+'" target="_blank" rel="noopener noreferrer">Downloads für Mac & Linux '+svg('arrow')+'</a></div>'
  return heading+mapChoice(a)+'<h3>Waffenstillstand zu Beginn</h3>'+
    '<div class="row">'+[0,60,180,300].map(v=>option('truce:'+v,v?v/60+' min':'Keiner',a.settings.truce===v)).join('')+'</div>'+
    '<p>Dein Rechner öffnet einen lokalen Zugang für den zweiten Spieler. Gib ihm die angezeigte Adresse und den Code. Die Verbindung im LAN ist unverschlüsselt.</p>'+
    '<p class="hint">Öffne die Partie nur in einem vertrauten Netz. Das Solo-Spiel wird automatisch gesichert.</p>'+
    '<div class="row">'+button('host','Partie eröffnen',true,'people')+'</div>'
}
function match(a:App) {
  const host=a.net?.host,waiting=a.status==='waiting'
  let html=title(waiting?'Warte auf Mitspieler':'Duell im LAN')
  html+='<p class="fine">'+(a.side?'Rot · Gegenburg':'Blau · Auenwacht')+' · '+landNames[a.state.land]+' · '+time(a.state.tick)+'</p>'
  if(host&&waiting)html+='<p>Öffne auf dem zweiten Gerät im selben Heimnetz eine dieser Adressen und gib den Code ein.</p>'+
    host.urls.map(u=>'<div class="address">'+escape(u)+'</div>').join('')+
    '<strong class="code">'+escape(host.code)+'</strong><p class="hint">'+escape(host.hint)+'</p>'
  else if(waiting)html+='<p>Im Terminal des Gastgebers stehen die Adresse und der Code für den zweiten Spieler. Der private Gastgeber-Link bleibt auf diesem Rechner.</p>'
  else if(a.status!=='playing')html+='<p>Die Verbindung ist unterbrochen. Der Spielstand bleibt beim Gastgeber. Sobald beide Spieler wieder da sind, geht es weiter.</p>'
  else html+='<p>Dein Ziel ist das Burgtor deines Gegners. Bei einem Verbindungsabbruch pausiert das Spiel nach fünf Sekunden.</p>'
  return html+'<div class="row">'+button('dismiss','Zur Karte',true)+(waiting||host?button('dialog:exit',host?'Partie schließen':'Verlassen'):button('surrender','Aufgeben'))+'</div>'
}
function finish(a:App) {
  const s=a.state,won=s.winner===a.side
  const story:Record<string,string>={surrender:won?'Dein Gegner hat sich ergeben.':'Du hast dich ergeben.',pact:'Drei Siegel bekräftigen den Handelspakt. Das Tal ist frei vom Zoll.',castle:won?'Das Tor der Gegenburg ist gefallen.':'Dein Burgtor ist gefallen.',defense:'Die dritte Angriffswelle ist abgewehrt. Die Wacht hat standgehalten.'}
  return title(won?'Sieg':'Niederlage',false,false)+'<div class="invite">'+symbol(won?12:11)+'<b>'+escape(story[s.ending])+'</b></div>'+
    '<p class="fine">'+modeNames[s.mode]+' · '+landNames[s.land]+' · '+time(s.tick)+'</p>'+
    '<div class="row">'+(a.net?button('leave',a.net.host?'LAN schließen':'Verlassen',true):button('continue','Frei weiterspielen',true)+button('dialog:new','Neue Partie'))+'</div>'
}
export function dialog(a:App) {
  switch(a.modal){
    case 'menu':return menu(a)
    case 'new':return fresh(a)
    case 'help':return help()
    case 'restore':return title('Spiel laden',true)+[SAVE,AUTO].map((k,i)=>{
      const name=i?'Automatische Sicherung':'Gespeicherte Partie',info=saved(k)
      return '<div class="scenarios">'+action('load:'+i,name,symbol(i?14:15)+'<span><b>'+name+'</b><small>'+escape(info||'Kein Spielstand')+'</small></span>'+svg('right'),'item',!info,'')+'</div>'
    }).join('')
    case 'lan':return lan(a)
    case 'match':return a.net?match(a):lan(a)
    case 'join':return title('Partie beitreten',false,false)+'<p>Gib den sechsstelligen Code des Gastgebers ein.</p><form id="join-form"><input id="join-code" autocomplete="off" autocapitalize="characters" maxlength="6" minlength="6" aria-label="Code" required placeholder="ABC234"><div class="row wide"><button class="choice primary" type="submit">Beitreten '+svg('arrow')+'</button></div></form><div class="row">'+button('dismiss','Alleine spielen')+'</div>'
    case 'finish':return finish(a)
    case 'surrender':return title('Aufgeben?')+'<p>Dein Gegner gewinnt das Duell.</p><div class="row">'+button('dismiss','Abbrechen')+button('confirm-surrender','Aufgeben',true)+'</div>'
    case 'exit':return title('LAN-Partie schließen?')+'<p>Die Verbindung beider Spieler endet. Der aktuelle Stand des Duells geht verloren.</p><div class="row">'+button('dismiss','Zurück')+button('leave','Schließen',true)+'</div>'
    case 'erase':return title('Gebäude abreißen?')+'<p>Du erhältst die Hälfte des Baumaterials zurück. Der Platz wird sofort frei.</p><div class="row">'+button('dismiss','Abbrechen')+button('confirm-erase','Abreißen',true)+'</div>'
    default:return ''
  }
}
