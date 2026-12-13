// Preload one coherent build for offline starts. Online requests always go
// to the preview so a running worker cannot hide a new renderer build.
const prefix = 'sunfold-shell-'
const cacheName = prefix + '__SUNFOLD_BUILD__'
const shell = new Set([
  '/', '/app.js', '/game.js', '/style.css', '/sound.js', '/performance.js',
  '/renderer.js', '/sunfold.js', '/sunfold_bg.wasm', '/sun.svg',
  '/manifest.webmanifest', '/sunfold-192.png', '/sunfold-512.png', '/sunfold-maskable.png',
  '/perf', '/perf.css', '/perf.js', '/routes.js',
  ...['cover', 'ridge', 'orbit', 'cruise', 'choir', 'amber', 'sun'].map(s => '/perf-' + s + '.webp')
])

self.addEventListener('install', event => {
  event.waitUntil(caches.open(cacheName).then(cache => cache.addAll([...shell])))
})

self.addEventListener('activate', event => {
  event.waitUntil(caches.keys().then(keys => Promise.all(
    keys.filter(key => key.startsWith(prefix) && key !== cacheName).map(key => caches.delete(key))
  )))
})

self.addEventListener('fetch', event => {
  const request = event.request
  if (request.method !== 'GET') return
  const url = new URL(request.url)
  if (url.origin !== self.location.origin) return
  const path = url.pathname === '/index.html' ? '/' :
    ['/perf/', '/perf.html'].includes(url.pathname) ? '/perf' : url.pathname
  if (!shell.has(path)) return
  event.respondWith(fetch(request).catch(async error => {
    const cached = await caches.match(path, {cacheName})
    if (!cached) throw error
    return cached
  }))
})
