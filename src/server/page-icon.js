// Run in the owning page and its network context. Do not insert nodes,
// switch tabs, relax CORS, or let navigations reuse a previous page's icon.
async expected => {
  if (location.href !== expected || !/^https?:$/.test(location.protocol)) return null;
  const links = [...document.querySelectorAll('link[rel~="icon" i][href]')]
    .filter(link => !link.media || matchMedia(link.media).matches)
    .reverse().sort((a,b) => Number(b.sizes.contains('32x32')) - Number(a.sizes.contains('32x32')));
  const load = async () => {
    for (const src of [...links.slice(0,2).map(l=>l.href), location.origin+'/favicon.ico']) {
      try {
        const url = new URL(src);
        if (url.username || url.password || !/^(https?:|data:|blob:)$/.test(url.protocol)) continue;
        if (url.protocol === 'data:' && (!src.startsWith('data:image/') || src.length > 350000)) continue;
        const image = new Image();
        image.crossOrigin = 'anonymous';
        image.referrerPolicy = 'no-referrer';
        image.src = src;
        await image.decode();
        if (location.href !== expected) return null;
        const canvas = document.createElement('canvas');
        canvas.width = canvas.height = 32;
        canvas.getContext('2d').drawImage(image,0,0,32,32);
        return canvas.toDataURL('image/png').split(',')[1];
      } catch {}
    }
    return null;
  };
  return Promise.race([load(),new Promise(resolve=>setTimeout(()=>resolve(null),1800))]);
}
