// The only door between the page and the app. The names are fixed here, and
// main.mjs checks every argument again. No Node API reaches the page.
const { contextBridge, ipcRenderer } = require('electron')

const commands = [
  'leave',
  'whole_screen',
  'save_chronicle',
  'keep_chronicle',
  'kept_chronicles',
  'forget_chronicle',
  'host_start',
  'host_frame',
  'host_close',
  'check_edition',
  'adopt_edition',
]

contextBridge.exposeInMainWorld('auenwacht', {
  async invoke(command, args) {
    if (!commands.includes(command)) throw 'Diesen Befehl kennt der Burgvogt nicht.'
    const reply = await ipcRenderer.invoke('auenwacht', command, args ?? {})
    if ('error' in reply) throw reply.error
    return reply.value
  },
})
