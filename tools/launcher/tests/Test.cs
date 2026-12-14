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
 static void Shot(ZonXForm f,string name){
    using(var b=new Bitmap(940,664)){
       using(var g=Graphics.FromImage(b)) {
          g.Clear(Color.FromArgb(19,20,30));
          typeof(ZonXForm).GetMethod("OnPaint",flags).Invoke(f,new object[]{new PaintEventArgs(g,new Rectangle(0,0,940,664))});
       }
       b.Save(Path.Combine(root,name+".png"),System.Drawing.Imaging.ImageFormat.Png);
    }
 }
 static void Paint(ZonXForm f){using(var b=new Bitmap(940,664))using(var g=Graphics.FromImage(b))typeof(ZonXForm).GetMethod("OnPaint",flags).Invoke(f,new object[]{new PaintEventArgs(g,new Rectangle(0,0,940,664))});}
 static void Click(ZonXForm f,int x,int y){Paint(f);typeof(ZonXForm).GetMethod("OnMouseDown",flags).Invoke(f,new object[]{new MouseEventArgs(MouseButtons.Left,1,x,y,0)});}
 static void Keyboard(ZonXForm f,Keys k){
    object[] args={new Message(),k};
    typeof(ZonXForm).GetMethod("ProcessCmdKey",flags).Invoke(f,args);
 }
 static void CheckPad(ZonXForm f,int[] positions){
    Paint(f);
    var hit=typeof(ZonXForm).GetMethod("EditorTarget",flags);
    for(int i=0;i<24;i++){
       int id=(int)hit.Invoke(f,new object[]{positions[2*i],positions[2*i+1]});
       Check(id==450+i,"controller target "+i+" got "+id);
    }
 }
 [STAThread] static int Main(){
 try{
    if(Process.GetProcessesByName("ZonX").Length!=0) throw new Exception("Close ZonX before running the isolated test.");
    int pct;string caption;
    Check(ZonXForm.InterpolateBar(0,800,0)==0&&ZonXForm.InterpolateBar(0,800,150)==600&&ZonXForm.InterpolateBar(0,800,350)==800,"bar interpolation");
    Check(ZonXForm.ParseProgress("prewarm: 352/800 pipelines (50 compiled, 302 cached, 448 waiting)",out pct,out caption)&&caption.Contains("50 compiled")&&caption.Contains("302 cached"),"cache counters");
    Check(ZonXForm.ParseProgress("prewarm: 30/60 pipelines",out pct,out caption)&&pct==50,"progress");
    Check(!ZonXForm.ParseProgress("prewarm: 0/0 pipelines",out pct,out caption),"zero total");
    Check(ZonXForm.Suggested(8192,6236)==2730&&ZonXForm.Suggested(16384,3977)==3977,"budget");
    using(var f=new ZonXForm(root,new string[0])){
       Shot(f,"quick");
       var fixture=Path.Combine(root,"controller-bindings.ini");
       Check(File.ReadAllText(fixture).Contains("foot.0x20=0:A"),"first run PC defaults");
       Click(f,760,120);Shot(f,"pc-defaults");
       Click(f,578,255);Click(f,740,480);Keyboard(f,Keys.J);Click(f,790,623);
       Check(File.ReadAllText(fixture).Contains("foot.0x20=0:NONE")&&File.ReadAllText(fixture).Contains("foot.0x4A=0:A"),"rebind jump");
       Click(f,760,120);Click(f,295,624);Click(f,790,623);
       Check(File.ReadAllText(fixture).Contains("foot.0x20=0:A")&&!File.ReadAllText(fixture).Contains("foot.0x20=0:NONE"),"restore preset");
       File.WriteAllText(fixture,"# Test custom bindings\n");
       Check(f.FormBorderStyle==FormBorderStyle.None&&f.Text=="ZonX 1.2.1","custom header");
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
       typeof(ZonXForm).GetMethod("OnMouseDown",flags).Invoke(f,new object[]{new MouseEventArgs(MouseButtons.XButton2,1,400,120,0)});
       Click(f,578,255);Click(f,405,477);Click(f,606,227);
       Click(f,540,525);Click(f,740,480);Keyboard(f,Keys.H);
       Click(f,179,110);Click(f,860,110);Click(f,400,259);Click(f,740,480);Keyboard(f,Keys.G);
       Click(f,301,110);Click(f,285,182);Click(f,405,477);Click(f,655,151);
       Click(f,540,525);Click(f,740,480);
       typeof(ZonXForm).GetMethod("OnMouseDown",flags).Invoke(f,new object[]{new MouseEventArgs(MouseButtons.XButton1,1,400,120,0)});
       Shot(f,"bindings-ps");Click(f,790,623);
       var file=Path.Combine(root,"controller-bindings.ini");
       string saved=File.ReadAllText(file);
       File.WriteAllText(Path.Combine(root,"integration.ini"),saved);
       Check(saved.Contains("foot.0x42=0:VIEW")&&saved.Contains("foot.0x06=0:X")&&saved.Contains("foot.0x48=1000:A+B")&&saved.Contains("foot.0x47=90:A+B")&&saved.Contains("boat.0x05=1000:LB+RT")&&saved.Contains("vehicle.0x47=0:LS_UP"),"context keyboard and mouse combo capture");
       Click(f,47,510);Click(f,540,480);Click(f,540,480);Click(f,842,524);Click(f,785,622);
       Check(File.ReadAllText(file).Contains("foot.0x48=1000:A+B")&&File.ReadAllText(file).Contains("foot.0x47=0:NONE")&&File.ReadAllText(file+".bak")==saved,"delete and backup");
       Click(f,47,510);Click(f,301,110);Click(f,540,480);Click(f,842,524);Click(f,40,630);
       Check(File.ReadAllText(file).Contains("0x05=1000:LB+RT"),"discard");
       Click(f,47,510);Click(f,301,110);Click(f,540,480);Click(f,842,524);Click(f,785,622);
       Check(File.ReadAllText(file).Contains("boat.0x05=0:NONE"),"restore stock");

       Click(f,250,175);Click(f,800,312);
       Check(f.Command().EnvironmentVariables["ZONX_UI_PROMPTS"]=="xbox","Xbox prompts");
       Click(f,250,221);Click(f,800,403);
       Check(f.Command().EnvironmentVariables["ZONX_UI_AMD_GEN"]=="rdna4","RDNA 4 choice");
       Click(f,250,221);Click(f,800,366);
       Check(f.Command().EnvironmentVariables["ZONX_UI_AMD_GEN"]=="rdna3","RDNA 3 choice");
       Click(f,47,510);Click(f,424,110);Click(f,578,255);Click(f,740,480);Keyboard(f,Keys.K);
       Click(f,545,110);Click(f,578,255);Click(f,740,480);Keyboard(f,Keys.K);
       Click(f,790,623);
       Check(File.ReadAllText(file).Contains("aircraft.0x4B=0:A")&&File.ReadAllText(file).Contains("passenger.0x4B=0:A"),"aircraft and passenger");
       Click(f,25,620);
       Check(f.Command().EnvironmentVariables["ZONX_UI_CONTROLS"]=="auto","reset");
       Check(!f.Command().Arguments.Contains("-NoPrewarm"),"prewarm on by default");
       Click(f,880,170);Shot(f,"mouse");Click(f,780,350);Click(f,880,220);Click(f,780,320);
       Click(f,880,276);Click(f,780,370);Click(f,880,370);Click(f,780,475);Shot(f,"skip");
       Click(f,50,410);Click(f,880,170);Click(f,780,310);Shot(f,"budget");
       Click(f,50,125);Click(f,560,120);Click(f,800,170);Shot(f,"resolutions");Click(f,800,308);
       Click(f,800,220);Shot(f,"render");Click(f,800,270);
       Shot(f,"display");
       Click(f,50,270);Keyboard(f,Keys.Down);Keyboard(f,Keys.Right);Keyboard(f,Keys.Right);
       Keyboard(f,Keys.Down);Keyboard(f,Keys.Down);Keyboard(f,Keys.Right);Keyboard(f,Keys.Right);
       Shot(f,"multiframe-custom");
       Click(f,50,313);Click(f,800,220);Click(f,800,440);
    }
    using(var f=new ZonXForm(root,new[]{"-SeriesX"})){
       Check(!f.Command().Arguments.Contains("-SeriesS"),"shortcut overrides saved console");
       Keyboard(f,Keys.Right);
       Keyboard(f,Keys.Left);
    }
    using(var f=new ZonXForm(root,new string[0])){
       var cmd=f.Command();Check(cmd.Arguments.Contains("-NoPrewarm"),"missing skip");
       using(var p=Process.Start(cmd)){if(!p.WaitForExit(15000)||p.ExitCode!=0)throw new Exception("skip failed");}
       string result=File.ReadAllText(Path.Combine(root,"probe.txt"));Console.WriteLine(result);
       Check(result.Contains("FEED_DIRECT=0 COPY_ON_GRAPHICS=0"),"queued upload defaults");
       Check(result.Contains("CONTROLS=pad PROMPTS=playstation")&&result.Contains("AMD_GEN=rdna2 KILLS_GO_ON= ")&&result.Contains("--stream-budget auto")&&result.Contains("--console series-s"),"environment");
       Check(result.Contains("RESOLUTION=2560x1440 UPSCALER=fsr UPSCALER_SCALE=0.6666666666666666 HUD_SCALE=125% FRAME_GENERATION=2x"),"saved display and HUD");
       Click(f,25,620);
    }
    using(var f=new ZonXForm(root,new string[0])){
       Check(f.Command().EnvironmentVariables["ZONX_UI_RESOLUTION"]==null&&!f.Command().Arguments.Contains("-NoPrewarm"),"reset persisted");
       Click(f,880,170);Click(f,790,265);Click(f,50,410);Click(f,880,170);Click(f,790,265);
       typeof(ZonXForm).GetMethod("BeginLaunch",flags).Invoke(f,null);
       var sw=Stopwatch.StartNew();bool seen=false;long firstProgress=-1;
       while(!f.IsDisposed&&sw.ElapsedMilliseconds<18000){Check(f.Result==0,"script failed with "+f.Result);
          Application.DoEvents();
          if(!seen&&!f.IsDisposed&&(int)typeof(ZonXForm).GetField("percent",flags).GetValue(f)==44){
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
    string prefs=Path.Combine(root,"launcher.ini");
    string beforeUploadTest=File.ReadAllText(prefs);
    foreach(string key in new[]{"FEED_DIRECT","COPY_ON_GRAPHICS"}){
       File.WriteAllText(prefs,beforeUploadTest+"\n"+key+"=On\n");
       using(var f=new ZonXForm(root,new string[0])){
           var env=f.Command().EnvironmentVariables;
           Check(env["ZONX_UI_"+key]=="1","independent upload override "+key);
           string other=key=="FEED_DIRECT"?"COPY_ON_GRAPHICS":"FEED_DIRECT";
           Check(env["ZONX_UI_"+other]==null,"leave other upload path queued");
       }
    }
    File.WriteAllText(prefs,beforeUploadTest);
    File.AppendAllText(prefs,"RESOLUTION=invalid\nUPSCALER_SCALE=invalid\nUNKNOWN=on\n");
    using(var f=new ZonXForm(root,new string[0])){
       var env=f.Command().EnvironmentVariables;
       Check(env["ZONX_UI_CONTROLS"]=="mnk"&&env["ZONX_UI_RESOLUTION"]==null&&env["ZONX_UI_UPSCALER_SCALE"]==null,"ignore invalid choices");
       Keyboard(f,Keys.Down);Keyboard(f,Keys.Down);Keyboard(f,Keys.Down);Keyboard(f,Keys.Left);
    }
    using(var f=new ZonXForm(root,new string[0])){
       Check(f.Command().EnvironmentVariables["ZONX_UI_FRAME_RATE"]=="40","keyboard persistence");
       Check(File.ReadAllText(Path.Combine(root,"options.ini")).Contains("frame_rate = 60"),"preserve options.ini");
    }
    using(var f=new ZonXForm(root,new string[0])){
       Shot(f,"quick-final");
       Keyboard(f,Keys.Control|Keys.F);
       foreach(var key in new[]{Keys.F,Keys.R,Keys.A,Keys.M,Keys.E})Keyboard(f,key);
       Shot(f,"search");
       Keyboard(f,Keys.Enter);
       Check(!(bool)typeof(ZonXForm).GetField("searching",flags).GetValue(f),"search navigation");
       Keyboard(f,Keys.Enter);
       Check((bool)typeof(ZonXForm).GetField("open",flags).GetValue(f),"enter opens setting");
       Keyboard(f,Keys.Escape);
       Click(f,500,40);
       foreach(var key in new[]{Keys.T,Keys.R,Keys.A,Keys.F,Keys.F,Keys.I,Keys.C})Keyboard(f,key);
       Click(f,295,161);
       Check((int)typeof(ZonXForm).GetField("page",flags).GetValue(f)==2,"locate traffic");
       Keyboard(f,Keys.Right);
       Check(f.Command().EnvironmentVariables["ZONX_UI_TRAFFIC_DENSITY"]!=null,"override traffic");
       Shot(f,"graphics");
       Click(f,70,554);
       Check((bool)typeof(ZonXForm).GetField("changedOnly",flags).GetValue(f),"custom settings filter");
       Shot(f,"modified");
       Keyboard(f,Keys.Escape);
       Click(f,830,555);
       Check(f.Command().EnvironmentVariables["ZONX_UI_TRAFFIC_DENSITY"]==null,"reset one option");
       Check(f.Command().EnvironmentVariables["ZONX_UI_FRAME_RATE"]=="40","preserve other options");
    }
    string data=Path.Combine(root,"data","7952987A");
    Directory.CreateDirectory(data);
    File.WriteAllText(Path.Combine(data,"settings.ini"),"resolution = 1920x1080\nframe_generator = fsr\nframe_generation = 2x\nreflex = off\nupscaler_sharpening = 0.3\n");
    using(var f=new ZonXForm(root,new string[0])){
       Click(f,25,620);
       Click(f,50,360);Shot(f,"tools");
       Click(f,800,230);
       Check(f.Command().EnvironmentVariables["ZONX_UI_WORLD_MENU"]=="0","one click hides cheats");
       Keyboard(f,Keys.Enter);
       Check(f.Command().EnvironmentVariables["ZONX_UI_WORLD_MENU"]==null,"one key restores cheats");
       Click(f,50,270);Shot(f,"performance-auto");
       var auto=(System.Collections.Generic.Dictionary<string,string>)typeof(ZonXForm).GetField("inherited",flags).GetValue(f);
       Check(auto["FRAME_GENERATOR"]=="FSR"&&auto["FRAME_GENERATION"]=="2x"&&auto["RESOLUTION"]=="1920x1080","saved F10 preview");
       Check(auto["SHARPENING"]=="0.3","saved F10 sharpening");
       var env=f.Command().EnvironmentVariables;
       Check(env["ZONX_UI_FRAME_GENERATOR"]==null&&env["ZONX_UI_FRAME_GENERATION"]==null,"auto values are previews only");
       Click(f,50,173);Shot(f,"display-auto");
       Keyboard(f,Keys.Control|Keys.F);
       foreach(var key in new[]{Keys.F,Keys.R,Keys.A,Keys.M,Keys.E})Keyboard(f,key);
       Shot(f,"find");
    }
    using(var f=new ZonXForm(root,new[]{"-NoPrewarm"})){
        Click(f,25,620);
        Click(f,50,270);Shot(f,"multiframe-off");
        Check(f.Command().EnvironmentVariables["ZONX_UI_MFG_MODE"]==null&&f.Command().EnvironmentVariables["ZONX_UI_MFG_MENU"]=="insert","standard path");
        Click(f,800,175);Shot(f,"multiframe-choices");Click(f,800,266);
        Check(f.Command().EnvironmentVariables["ZONX_UI_MFG_MODE"]=="fsr"&&f.Command().EnvironmentVariables["ZONX_UI_MFG_RATE"]=="2","FSR default 2x");
        Shot(f,"multiframe-fsr");
        Keyboard(f,Keys.Down);Keyboard(f,Keys.Down);
        Keyboard(f,Keys.Right);
        Check(f.Command().EnvironmentVariables["ZONX_UI_FSR_VERSION"]=="3.1","FSR upscaler version 3.1");
        Keyboard(f,Keys.Right);
        Check(f.Command().EnvironmentVariables["ZONX_UI_FSR_VERSION"]=="4","FSR upscaler version 4.x");
        Keyboard(f,Keys.Up);
        foreach(string rate in new[]{"3","4","2","3"}){
            Keyboard(f,Keys.Right);
            var settings=f.Command().EnvironmentVariables;
            Check(settings["ZONX_UI_MFG_MODE"]=="fsr"&&settings["ZONX_UI_MFG_RATE"]==rate,"FSR "+rate);
            Check(settings["ZONX_UI_FSR_VERSION"]==(rate=="2"?"4":null),"Only native FSR gets the version override");
            Shot(f,"multiframe-fsr-"+rate);
        }
        Keyboard(f,Keys.Up);Keyboard(f,Keys.Right);
        Check(f.Command().EnvironmentVariables["ZONX_UI_MFG_MODE"]=="dlss","DLSS profile");
        Keyboard(f,Keys.Down);
        foreach(string rate in new[]{"2","3","4","1"}){
            var env=f.Command().EnvironmentVariables;
            Check(env["ZONX_UI_MFG_RATE"]==rate&&env["ZONX_UI_MFG_HUD"]==null,"DLSS "+rate);
            Shot(f,"multiframe-dlss-"+rate);
            Keyboard(f,Keys.Right);
        }
        Check(f.Command().EnvironmentVariables["ZONX_UI_MFG_RATE"]=="2","rate wraps through 1x");
        Keyboard(f,Keys.Up);Keyboard(f,Keys.Right);
        Check(f.Command().EnvironmentVariables["ZONX_UI_MFG_MODE"]==null,"mode wraps to off");
    }
    foreach(var old in new[]{"FSR 4","FSR 3 MFG","DLSS MFG","FSR + XeFG","DLSS + XeFG","XeFG"}){
        File.WriteAllText(prefs,"MFG_MODE="+old+"\nMFG_RATE=6x\nMFG_HUD=Off\n");
        using(var f=new ZonXForm(root,new string[0])){
            var env=f.Command().EnvironmentVariables;
            bool dlss=old.StartsWith("DLSS");
            Check(env["ZONX_UI_MFG_RATE"]==(dlss?"4":"2")&&env["ZONX_UI_MFG_MODE"]==(dlss?"dlss":"fsr"),"legacy profile");
            Click(f,50,270);
            if(!dlss)Keyboard(f,Keys.Right);
            Check(f.Command().EnvironmentVariables["ZONX_UI_MFG_RATE"]=="4","legacy DLSS capped");
            Keyboard(f,Keys.Down);Keyboard(f,Keys.Left);
        }
        using(var f=new ZonXForm(root,new string[0])){
            Check(f.Command().EnvironmentVariables["ZONX_UI_MFG_RATE"]=="3","3x restored");
            Click(f,50,270);Keyboard(f,Keys.Down);Click(f,25,620);Paint(f);
            Check(f.Command().EnvironmentVariables["ZONX_UI_MFG_MODE"]==null,"reset profile");
        }
    }
    File.WriteAllText(prefs,@"MFG_MODE=FSR
MFG_FSR_RATE=4x
MFG_RATE=5x
UPSCALER=DLSS
FRAME_GENERATION=3x
FRAME_GENERATOR=DLSS
");
    using(var f=new ZonXForm(root,new string[0])){
        var env=f.Command().EnvironmentVariables;
        Check(env["ZONX_UI_MFG_RATE"]=="4"&&env["ZONX_UI_UPSCALER"]=="fsr"&&env["ZONX_UI_FRAME_GENERATOR"]==null&&env["ZONX_UI_FRAME_GENERATION"]==null,"FSR profile isolates custom settings");
        Click(f,50,270);Keyboard(f,Keys.Right);
        Check(f.Command().EnvironmentVariables["ZONX_UI_MFG_RATE"]=="4","old 5x capped");
        Click(f,50,173);Shot(f,"display-profile");Click(f,50,270);Shot(f,"performance-profile");
        var pages=(string[])typeof(ZonXForm).GetField("pages",flags).GetValue(f);
        Check(Array.IndexOf(pages,"Performance")==3&&Array.IndexOf(pages,"Multi-frame")==-1,"single Performance page");
        Click(f,850,280);
        Check(f.Command().EnvironmentVariables["ZONX_UI_ANTILAG2"]=="0","Anti-Lag on Performance page");
        Click(f,850,280);
        Check(f.Command().EnvironmentVariables["ZONX_UI_ANTILAG2"]==null,"restore Anti-Lag");
        Click(f,50,270);Keyboard(f,Keys.Right);
        Check(f.Command().EnvironmentVariables["ZONX_UI_FRAME_GENERATION"]=="3x","custom restored");
        Keyboard(f,Keys.Down);Keyboard(f,Keys.Down);Keyboard(f,Keys.Down);
        Keyboard(f,Keys.Right);Keyboard(f,Keys.Right);
        Check(f.Command().EnvironmentVariables["ZONX_UI_FRAME_GENERATION"]==null,"Custom DLSS wraps after 4x");
        Keyboard(f,Keys.Up);
        Keyboard(f,Keys.Right);Keyboard(f,Keys.Right);Keyboard(f,Keys.Right);
        Keyboard(f,Keys.Down);Keyboard(f,Keys.Left);
        Check(f.Command().EnvironmentVariables["ZONX_UI_FRAME_GENERATION"]=="6x","Custom MVFG remains available");
        Click(f,25,620);
    }
    int uploadCase=0;
    foreach(var row in new[]{
       new[]{"6236","","auto","0",""},
       new[]{"6236","STREAM_BUDGET=Console default","title","1",""},
       new[]{"2500","","2500","1",""},
       new[]{"auto","SHARPENING=0.5","auto","1","0.5"}
    }){
       var ini=Path.Combine(root,"options.ini");
       string original="stream_budget = "+row[0]+"\n";
       File.WriteAllText(ini,original);
       int direct=uploadCase&1, graphics=uploadCase>>1;
       uploadCase++;
       File.WriteAllText(Path.Combine(root,"launcher.ini"),"SeriesS=Series X\nRESOLUTION=2560x1600\n"+row[1]
           +(direct==1?"\nFEED_DIRECT=On":"")+(graphics==1?"\nCOPY_ON_GRAPHICS=On":""));
       using(var f=new ZonXForm(root,new[]{"-SeriesS","-NoPrewarm"}))
       using(var p=Process.Start(f.Command())){
           Check(p.WaitForExit(15000)&&p.ExitCode==0,"profile probe");
           string line=File.ReadAllText(Path.Combine(root,"probe.txt"));
           Check(line.Contains("--console series-s --stream-budget "+row[2]+" --"),line);
           Check(line.Contains(" FEED_DIRECT="+direct+" COPY_ON_GRAPHICS="+graphics+" "),line);
           Check(line.Contains(" RESOLUTION=2560x1600 ")&&line.EndsWith(" SHARPENING="+row[4]+" STREAM_AUTO="+row[3]),line);
           Check(File.ReadAllText(ini)==original,"keep saved stream budget");
       }
    }
    Console.WriteLine("PASS");return 0;
 }catch(Exception e){Console.WriteLine(e);return 1;}
 }
}
