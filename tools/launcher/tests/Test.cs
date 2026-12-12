using System;
using System.Windows.Forms;
using System.Drawing;
using System.IO;
using System.Diagnostics;
using System.Reflection;
class Test {
 static BindingFlags flags=BindingFlags.Instance|BindingFlags.NonPublic;
 static string root=AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\');
 static void Check(bool ok,string msg){if(!ok)throw new Exception(msg);}
 static void Shot(Sunset f,string name){
    using(var b=new Bitmap(940,664)){
       using(var g=Graphics.FromImage(b)) {
          g.Clear(Color.FromArgb(19,20,30));
          typeof(Sunset).GetMethod("OnPaint",flags).Invoke(f,new object[]{new PaintEventArgs(g,new Rectangle(0,0,940,664))});
       }
       b.Save(Path.Combine(root,name+".png"),System.Drawing.Imaging.ImageFormat.Png);
    }
 }
 static void Paint(Sunset f){using(var b=new Bitmap(940,664))using(var g=Graphics.FromImage(b))typeof(Sunset).GetMethod("OnPaint",flags).Invoke(f,new object[]{new PaintEventArgs(g,new Rectangle(0,0,940,664))});}
 static void Click(Sunset f,int x,int y){Paint(f);typeof(Sunset).GetMethod("OnMouseDown",flags).Invoke(f,new object[]{new MouseEventArgs(MouseButtons.Left,1,x,y,0)});}
 static void Keyboard(Sunset f,Keys k){
    object[] args={new Message(),k};
    typeof(Sunset).GetMethod("ProcessCmdKey",flags).Invoke(f,args);
 }
 static void CheckPad(Sunset f,int[] positions){
    Paint(f);
    var hit=typeof(Sunset).GetMethod("EditorTarget",flags);
    for(int i=0;i<24;i++){
       int id=(int)hit.Invoke(f,new object[]{positions[2*i],positions[2*i+1]});
       Check(id==450+i,"controller target "+i+" got "+id);
    }
 }
 [STAThread] static int Main(){
 try{
    if(Process.GetProcessesByName("larp").Length!=0) throw new Exception("Close Larp before running the isolated test.");
    int pct;string caption;
    Check(Sunset.InterpolateBar(0,800,0)==0&&Sunset.InterpolateBar(0,800,150)==600&&Sunset.InterpolateBar(0,800,350)==800,"bar interpolation");
    Check(Sunset.ParseProgress("prewarm: 352/800 pipelines (50 compiled, 302 cached, 448 waiting)",out pct,out caption)&&caption.Contains("50 compiled")&&caption.Contains("302 cached"),"cache counters");
    Check(Sunset.ParseProgress("prewarm: 30/60 pipelines",out pct,out caption)&&pct==50,"progress");
    Check(!Sunset.ParseProgress("prewarm: 0/0 pipelines",out pct,out caption),"zero total");
    Check(Sunset.Suggested(8192,6236)==2730&&Sunset.Suggested(16384,3977)==3977,"budget");
    using(var f=new Sunset(root,new string[0])){
       Shot(f,"quick");
       var fixture=Path.Combine(root,"controller-bindings.ini");
       Check(File.ReadAllText(fixture).Contains("foot.0x20=0:A"),"first run PC defaults");
       Click(f,760,120);Shot(f,"pc-defaults");
       Click(f,578,255);Click(f,740,480);Keyboard(f,Keys.J);Click(f,790,623);
       Check(File.ReadAllText(fixture).Contains("foot.0x20=0:NONE")&&File.ReadAllText(fixture).Contains("foot.0x4A=0:A"),"rebind jump");
       Click(f,760,120);Click(f,295,624);Click(f,790,623);
       Check(File.ReadAllText(fixture).Contains("foot.0x20=0:A")&&!File.ReadAllText(fixture).Contains("foot.0x20=0:NONE"),"restore preset");
       File.WriteAllText(fixture,"# Test custom bindings\n");
       Check(f.FormBorderStyle==FormBorderStyle.None&&f.Text=="ZonX","custom header");
       Click(f,760,120);
       CheckPad(f,new[]{578,255,606,227,550,227,578,199,285,182,655,182,285,151,655,151,
          362,226,525,290,439,226,501,226,415,275,415,315,395,295,435,295,
          362,194,362,258,330,226,394,226,525,258,525,322,493,290,557,290});
       Click(f,860,110);
       CheckPad(f,new[]{605,264,637,232,573,232,605,200,285,182,655,182,285,151,655,151,
          400,291,540,291,369,184,571,184,335,208,335,256,311,232,359,232,
          400,259,400,323,368,291,432,291,540,259,540,323,508,291,572,291});
       Click(f,470,205);Click(f,740,480);Keyboard(f,Keys.B);
       Click(f,717,110);Click(f,578,255);Click(f,405,477);Click(f,606,227);
       Click(f,324,525);Click(f,738,480);Keyboard(f,Keys.G);
       Shot(f,"bindings");
       Click(f,405,477);Click(f,550,227);Click(f,190,525);Click(f,740,480);
       typeof(Sunset).GetMethod("OnMouseDown",flags).Invoke(f,new object[]{new MouseEventArgs(MouseButtons.XButton2,1,400,120,0)});
       Click(f,578,255);Click(f,405,477);Click(f,606,227);
       Click(f,540,525);Click(f,740,480);Keyboard(f,Keys.H);
       Click(f,179,110);Click(f,860,110);Click(f,400,259);Click(f,740,480);Keyboard(f,Keys.G);
       Click(f,301,110);Click(f,285,182);Click(f,405,477);Click(f,655,151);
       Click(f,540,525);Click(f,740,480);
       typeof(Sunset).GetMethod("OnMouseDown",flags).Invoke(f,new object[]{new MouseEventArgs(MouseButtons.XButton1,1,400,120,0)});
       Shot(f,"bindings-ps");Click(f,790,623);
       var file=Path.Combine(root,"controller-bindings.ini");
       string saved=File.ReadAllText(file);
       File.WriteAllText(Path.Combine(root,"integration.ini"),saved);
       Check(saved.Contains("foot.0x42=0:VIEW")&&saved.Contains("foot.0x06=0:X")&&saved.Contains("foot.0x48=1000:A+B")&&saved.Contains("foot.0x47=90:A+B")&&saved.Contains("boat.0x05=1000:LB+RT")&&saved.Contains("vehicle.0x47=0:LS_UP"),"context keyboard and mouse combo capture");
       Click(f,47,345);Click(f,540,480);Click(f,540,480);Click(f,842,524);Click(f,785,622);
       Check(File.ReadAllText(file).Contains("foot.0x48=1000:A+B")&&File.ReadAllText(file).Contains("foot.0x47=0:NONE")&&File.ReadAllText(file+".bak")==saved,"delete and backup");
       Click(f,47,345);Click(f,301,110);Click(f,540,480);Click(f,842,524);Click(f,40,630);
       Check(File.ReadAllText(file).Contains("0x05=1000:LB+RT"),"discard");
       Click(f,47,345);Click(f,301,110);Click(f,540,480);Click(f,842,524);Click(f,785,622);
       Check(File.ReadAllText(file).Contains("boat.0x05=0:NONE"),"restore stock");

       Click(f,250,175);Click(f,800,312);
       Check(f.Command().EnvironmentVariables["ZONX_UI_PROMPTS"]=="xbox","Xbox prompts");
       Click(f,250,221);Click(f,800,403);
       Check(f.Command().EnvironmentVariables["ZONX_UI_AMD_GEN"]=="rdna4","RDNA 4 choice");
       Click(f,250,221);Click(f,800,366);
       Check(f.Command().EnvironmentVariables["ZONX_UI_AMD_GEN"]=="rdna3","RDNA 3 choice");
       Click(f,47,345);Click(f,424,110);Click(f,578,255);Click(f,740,480);Keyboard(f,Keys.K);
       Click(f,545,110);Click(f,578,255);Click(f,740,480);Keyboard(f,Keys.K);
       Click(f,790,623);
       Check(File.ReadAllText(file).Contains("aircraft.0x4B=0:A")&&File.ReadAllText(file).Contains("passenger.0x4B=0:A"),"aircraft and passenger");
       Click(f,25,620);
       Check(f.Command().EnvironmentVariables["ZONX_UI_CONTROLS"]=="auto","reset");
       Check(!f.Command().Arguments.Contains("-NoPrewarm"),"prewarm on by default");
       Click(f,880,170);Shot(f,"mouse");Click(f,780,350);Click(f,880,220);Click(f,780,320);
       Click(f,880,276);Click(f,780,370);Click(f,880,370);Click(f,780,475);Shot(f,"skip");
       Click(f,50,290);Click(f,880,170);Click(f,780,310);Shot(f,"budget");
       var cmd=f.Command();Check(cmd.Arguments.Contains("-NoPrewarm"),"missing skip");
       using(var p=Process.Start(cmd)){if(!p.WaitForExit(15000)||p.ExitCode!=0)throw new Exception("skip failed");}
       string result=File.ReadAllText(Path.Combine(root,"probe.txt"));Console.WriteLine(result);
       Check(result.Contains("CONTROLS=pad PROMPTS=playstation")&&result.Contains("AMD_GEN=rdna2 KILLS_GO_ON= ")&&result.Contains("--stream-budget auto")&&result.Contains("--console series-s"),"environment");
    }
    using(var f=new Sunset(root,new string[0])){
       Click(f,880,170);Click(f,790,265);Click(f,50,290);Click(f,880,170);Click(f,790,265);
       typeof(Sunset).GetMethod("BeginLaunch",flags).Invoke(f,null);
       var sw=Stopwatch.StartNew();bool seen=false;long firstProgress=-1;
       while(!f.IsDisposed&&sw.ElapsedMilliseconds<18000){Check(f.Result==0,"script failed with "+f.Result);
          Application.DoEvents();
          if(!seen&&!f.IsDisposed&&(int)typeof(Sunset).GetField("percent",flags).GetValue(f)==44){
              if(firstProgress<0)firstProgress=sw.ElapsedMilliseconds;
              if(sw.ElapsedMilliseconds-firstProgress>=310){Shot(f,"progress");seen=true;}
          }
          System.Threading.Thread.Sleep(75);
       }
       Check(f.IsDisposed&&seen&&f.Result==0,"automatic close or progress");
       System.Threading.Thread.Sleep(1250);
       string result=File.ReadAllText(Path.Combine(root,"probe.txt"));Console.WriteLine(result);
       Check(result.Contains("--stream-budget title")&&result.Contains("CONTROLS=mnk PROMPTS=keys"),"console setting");
    }
    Console.WriteLine("PASS");return 0;
 }catch(Exception e){Console.WriteLine(e);return 1;}
 }
}
