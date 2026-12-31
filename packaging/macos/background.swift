// Native Finder background. The two icons and their labels belong to Finder.
import AppKit

let W = 680, H = 422
func color(_ rgb: Int, _ alpha: CGFloat = 1) -> NSColor {
    NSColor(srgbRed: CGFloat(rgb >> 16) / 255, green: CGFloat((rgb >> 8) & 255) / 255,
            blue: CGFloat(rgb & 255) / 255, alpha: alpha)
}
func rect(_ x:Int,_ y:Int,_ w:Int,_ h:Int,_ rgb:Int,_ alpha:CGFloat = 1) {
    color(rgb,alpha).setFill()
    NSRect(x:x,y:H-y-h,width:w,height:h).fill()
}
func text(_ line:String, _ y:Int, _ size:CGFloat, _ weight:NSFont.Weight, _ ink:Int, _ tracking:CGFloat) {
    let attrs:[NSAttributedString.Key:Any] = [
        .font: NSFont.systemFont(ofSize:size, weight:weight), .kern:tracking,
        .foregroundColor:color(ink)]
    let bounds = line.size(withAttributes:attrs)
    line.draw(at: NSPoint(x: (CGFloat(W)-bounds.width)/2, y:CGFloat(H-y)-bounds.height/2), withAttributes:attrs)
}
func render(_ scale:Int) throws {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil,pixelsWide:W*scale,pixelsHigh:H*scale,
        bitsPerSample:8,samplesPerPixel:4,hasAlpha:true,isPlanar:false,colorSpaceName:.deviceRGB,
        bytesPerRow:0,bitsPerPixel:0)!
    rep.size = NSSize(width:W,height:H)
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep:rep)
    let sky = NSGradient(colors:[color(0xa7a5ef),color(0xdcd9fe),color(0xf6eafe),
        color(0xffceb4),color(0x9288d1)])!
    sky.draw(in:NSRect(x:0,y:0,width:W,height:H),angle:-90)
    // Distant stars, thin high-altitude clouds and a pixel sun.
    for (x,y,s) in [(47,54,3),(99,92,2),(161,33,2),(544,72,3),(599,40,2),(634,100,2),(447,27,1),(54,170,1),(616,191,1)] {
        rect(x-s,y,3*s,s,0xfff9dc)
        rect(x,y-s,s,3*s,0xfff9dc)
    }
    for (x,y,w) in [(0,106,58),(24,102,16),(572,134,83),(544,138,52),(56,217,20),(601,218,79),(532,289,44),(453,295,22),(62,280,38)] {
        rect(x,y,w,3,0xffffff,0.38)
    }
    for i in -10...10 {
        let r = Int((110.25-Double(i*i)).squareRoot())
        rect(466-r*3,318+i*3,6*r+3,3,0xfff7cf)
    }
    // Offset ridges on a regular 3 pt pixel grid.
    var seed: UInt32 = 112
    func random(_ n:Int) -> Int {
        seed = seed &* 1664525 &+ 1013904223
        return Int(seed>>12)%n
    }
    func ridge(_ levels:[Int], _ ink:Int, pines:Int) {
        for x in stride(from:0,to:W,by:3) {
            let u=Double(x)*Double(levels.count-1)/Double(W)
            let a=Int(u)
            let y=3*(Int(Double(levels[a])+Double(levels[a+1]-levels[a])*(u-Double(a)))/3+random(2))
            rect(x,y,3,H-y,ink)
            if pines>0 && random(6)==1 {
                let height=4+random(pines)
                for n in 0...height {
                    let r=max(0, (n+1)/3 - (n%4==0 ? 1:0))
                    rect(x-3*r,y-3*(height-n),6*r+3,3,ink)
                }
            }
        }
    }
    ridge([249,293,322,300,332,307,336,321,350,331,345,308,334,292,322,277,258],0xae93cc,pines:0)
    ridge([278,317,345,328,360,341,374,345,355,344,366,327,355,339,300],0x897bc1,pines:0)
    ridge([327,367,370,389,369,384,374,395,355,368,326],0x605998,pines:6)
    ridge([357,401,396,411,425,417,403,407,356],0x373664,pines:13)
    // Direction and copy are baked in at Retina resolution.
    for x in stride(from:280,through:316,by:12) {
        rect(x,189,6,6,0x604aad,CGFloat(x-270)/60)
    }
    rect(328,189,64,6,0x5943a9)
    for i in 0...2 {
        rect(374+i*6,171+i*6,9,7,0x5943a9)
        rect(374+i*6,207-i*6,9,7,0x5943a9)
    }
    text("Tocanix",55,40,.bold,0x282344,-1.3)
    text("Arraste o Tocanix para a pasta Aplicativos.",99,16,.medium,0x453b68,-0.2)
    NSGraphicsContext.restoreGraphicsState()
    let suffix = scale == 2 ? "@2x" : ""
    try rep.representation(using:.png,properties:[:])!.write(to:URL(fileURLWithPath:"target/sky\(suffix).png"))
}
try render(1)
try render(2)
