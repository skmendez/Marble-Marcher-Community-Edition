// Standalone windows should stay inside the app when starting a benchmark.
// In a tab the benchmark opens separately to preserve the current flight.
if (matchMedia('(display-mode: standalone)').matches) {
  const link = document.getElementById('benchmarkLink')
  if (link) {
    link.removeAttribute('target')
    link.href = '/perf#amber'
  }
  const mode = document.getElementById('launchMode')
  if (mode) mode.textContent = 'Installed app'
} else {
  const panel = document.getElementById('install')
  if (panel) {
    const button = document.getElementById('installButton')
    const hint = document.getElementById('installHint')
    const show = () => { panel.hidden = location.hash !== '#install' && button.hidden }
    show()
    addEventListener('hashchange', show)
    addEventListener('beforeinstallprompt', event => {
      event.preventDefault()
      button.hidden = false
      hint.hidden = true
      show()
      button.onclick = async () => {
        button.hidden = true
        hint.hidden = false
        button.onclick = null
        try {
          await event.prompt()
          if ((await event.userChoice).outcome === 'accepted') {
            hint.textContent = 'Installing Sunfold…'
          }
        } catch {
          // Keep the browser menu instructions if the prompt expired.
        }
        show()
      }
    })
    addEventListener('appinstalled', () => {
      button.hidden = true
      hint.hidden = false
      hint.textContent = 'Open Sunfold from your home screen.'
      panel.hidden = false
    })
  }
}

if (isSecureContext && 'serviceWorker' in navigator) {
  navigator.serviceWorker.register('/sw.js').catch(error => {
    console.warn('Offline startup unavailable', error)
  })
}
