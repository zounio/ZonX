# Generate native 32-bit Windows icons with a transparent mask at each DPI.
Add-Type -AssemblyName System.Drawing
$ErrorActionPreference='Stop'
$refs=@('System.Drawing')
if($PSVersionTable.PSEdition -eq 'Core'){
    $refs=@([Drawing.Bitmap].Assembly.Location,[Drawing.PointF].Assembly.Location,[System.ComponentModel.TypeConverter].Assembly.Location)
    $refs+=(Get-ChildItem "$PSHOME/System.Private.Windows.*.dll").FullName
}
Add-Type -ReferencedAssemblies $refs -TypeDefinition @"
using System;
using System.IO;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
public static class SunsetMark {
    static PointF[] Points(params int[] xy) {
        var p=new PointF[xy.Length/2];
        for(int i=0;i<p.Length;i++)p[i]=new PointF(xy[2*i],xy[2*i+1]);
        return p;
    }
    static byte[] Frame(int size) {
        using(var bmp=new Bitmap(size,size,PixelFormat.Format32bppArgb))
        using(var output=new MemoryStream())
        using(var w=new BinaryWriter(output)) {
            using(var g=Graphics.FromImage(bmp))
            using(var plate=new GraphicsPath())
            using(var gradient=new LinearGradientBrush(new Rectangle(0,0,256,256),Color.FromArgb(29,31,49),Color.FromArgb(57,31,42),55f))
            using(var orange=new SolidBrush(Color.FromArgb(255,117,72)))
            using(var edge=new Pen(Color.FromArgb(100,230,182,162),3)) {
                g.SmoothingMode=SmoothingMode.AntiAlias;
                g.PixelOffsetMode=PixelOffsetMode.Half;
                g.ScaleTransform(size/256f,size/256f);
                plate.AddArc(3,3,102,102,180,90);
                plate.AddArc(151,3,102,102,270,90);
                plate.AddArc(151,151,102,102,0,90);
                plate.AddArc(3,151,102,102,90,90);
                plate.CloseFigure();
                g.FillPath(gradient,plate);
                g.DrawPath(edge,plate);
                g.FillPolygon(Brushes.White,Points(33,67,128,67,124,91,64,160,105,160,100,189,14,189,18,165,78,96,28,96));
                g.FillPolygon(orange,Points(136,67,174,67,185,101,206,67,243,67,198,128,228,189,189,189,173,153,146,189,106,189,161,124));
            }
            int stride=((size+31)/32)*4;
            byte[] mask=new byte[stride*size];
            w.Write(40);w.Write(size);w.Write(size*2);w.Write((short)1);w.Write((short)32);
            w.Write(0);w.Write(size*size*4);w.Write(new byte[16]);
            for(int y=0;y<size;y++)for(int x=0;x<size;x++){
                var pixel=bmp.GetPixel(x,size-y-1);
                w.Write(pixel.ToArgb());
                if(pixel.A==0)mask[y*stride+x/8]|=(byte)(128>>(x%8));
            }
            w.Write(mask);
            return output.ToArray();
        }
    }
    public static void Write(string file) {
        int[] sizes={16,20,24,32,40,48,64,96,128,256};
        using(var w=new BinaryWriter(File.Create(file))) {
            w.Write((short)0);w.Write((short)1);w.Write((short)sizes.Length);
            int offset=6+16*sizes.Length;
            var frames=Array.ConvertAll(sizes,Frame);
            for(int i=0;i<sizes.Length;i++){
                w.Write((byte)sizes[i]);w.Write((byte)sizes[i]);w.Write((short)0);
                w.Write((short)1);w.Write((short)32);w.Write(frames[i].Length);w.Write(offset);
                offset+=frames[i].Length;
            }
            foreach(var frame in frames)w.Write(frame);
        }
    }
}
"@
[SunsetMark]::Write((Join-Path $PSScriptRoot 'zx.ico'))
