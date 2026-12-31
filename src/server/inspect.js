(() => {
    const width = innerWidth, height = innerHeight;
    const fields = [...document.querySelectorAll('input[type=search],input[name=q],input[name=search],textarea[name=q],[role=searchbox]')];
    const field = fields.map(f => f.getBoundingClientRect()).find(b => b.width && b.height && b.bottom>0 && b.top<height && b.left<width && b.right>0);
    const search = field ? [Math.floor(field.x+field.width/2), Math.floor(field.y+field.height/2)] : null;
    return {title: document.title.slice(0, 100), width, height, search};
})()
