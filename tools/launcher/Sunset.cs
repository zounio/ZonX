using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

// A session-only editor. The child script validates each supported value after
// loading its defaults. No edits to options.ini or the user's environment.
sealed partial class Sunset : Form
{
    sealed class Option
    {
        public string Name, Key, Help;
        public string[] Values;
        public int Index, Initial;
        public string Value { get { return Values[Index]; } }
        public Option(string name,string key,string values,string help) {
            Name=name; Key=key; Values=values.Split('|'); Help=help;
        }
    }

    readonly string[] pages={"Quick setup","Graphics","Input & tools","Advanced"};
    readonly Option[][] options={
        new[]{
            new Option("Input method","CONTROLS","Automatic|Mouse & keyboard|Xbox controller|PlayStation controller|Gamepad (auto icons)","Choose how you play. Xbox and PlayStation select gamepad input and matching button icons."),
            new Option("GPU profile","AMD_GEN","Auto|RDNA 2|RDNA 3|RDNA 4","Auto detects your GPU. RX 6000 uses RDNA 2, RX 7000 uses RDNA 3 and RX 9000 uses RDNA 4."),
            new Option("Console","SeriesS","Series X|Series S","Choose the console profile for this run."),
            new Option("Frame-rate cap","FRAME_RATE","30|40|60","Game frames per second before frame generation."),
            new Option("Shader prewarm","NoPrewarm","Prewarm before play|Skip prewarm","Prepare shaders and pipelines before starting for smoother gameplay."),
            new Option("Intro video","Intro","Skip|Play","Play the intro video when the game starts.")
        },
        new[]{
            new Option("FSR frame generation","FSR_FG_VERSION","4.0.2|3.1.6","Choose the FSR frame generation library version."),
            new Option("Separate HUD layer","FSR_FG_UI","On|Off","Keep the HUD sharp across generated frames."),
            new Option("AMD Anti-Lag 2","ANTILAG2","On|Off","Reduce input latency on supported hardware."),
            new Option("Performance HUD","PERF_OVERLAY","Saved setting|Off|Compact|Detailed","F9 cycles performance views while playing.")
        },
        new[]{
            new Option("Adaptive triggers","DS_TRIGGERS","On|Off","Enable adaptive triggers on compatible DualSense controllers."),
            new Option("World menu","WORLD_MENU","On|Off","Include World actions in F10 settings."),
            new Option("Trainer","TRAINER","On|Off","Enable the built-in trainer for this session.")
        },
        new[]{
            new Option("Stream budget","STREAM_BUDGET","Saved setting|Console default|Hardware suggestion",""),
            new Option("Direct GPU uploads","FEED_DIRECT","On|Off","Use GPU upload memory when available."),
            new Option("Storage workers","DSTORAGE_WORKERS","8|12|4","Choose the number of storage worker threads."),
            new Option("Graphics queue copies","COPY_ON_GRAPHICS","On|Off","Route small transfers through the graphics queue."),
            new Option("CPU sampling","CpuSample","Off|On","Collect diagnostic CPU samples for this launch.")
        }
    };
    readonly string here;
    readonly string[] passthrough;
    readonly Color coral=Color.FromArgb(255,137,111),light=Color.FromArgb(249,247,246),
        muted=Color.FromArgb(189,186,202),dark=Color.FromArgb(19,20,30),gold=Color.FromArgb(255,202,143);
    int page,row,phase,percent=-1;
    int hover=-1,choice=-1;
    bool open;
    int PopupY { get {
        int below=156+row*51+51;
        return below+Current[row].Values.Length*42>579 ? below-54-Current[row].Values.Length*42 : below;
    }}
    int Target(int x,int y){
        if(y<80&&!recording)return y>=18&&y<62&&x>=830&&x<926?(x<878?40:child==null?41:-1):-1;
        if(editing)return EditorTarget(x,y);
        if(!open&&x>=12&&x<196&&y>=328&&y<375)return 32;
        if(!open&&(page==0||page==2)&&x>=708&&x<=907&&y>=98&&y<=142)return 32;
        if(open)return x>=552&&x<=907&&y>=PopupY&&y<PopupY+Current[row].Values.Length*42?100+(y-PopupY)/42:-1;
        if(x>=735&&x<=907&&y>=605&&y<=651)return 30;
        if(x>=12&&x<195&&y>=603&&y<652)return 31;
        if(x>=12&&x<196&&y>=106&&y<322)return 20+(y-106)/54;
        if(x>=237&&x<=907&&y>=156&&y<156+Current.Length*51)return (y-156)/51;
        return -1;
    }
    void Hover(int target){
        if(hover==target)return;
        hover=target;
        if(open&&target>=100)choice=target-100;
        Cursor=target<0?Cursors.Default:Cursors.Hand;
        Invalidate();
    }
    protected override void OnMouseMove(MouseEventArgs e){
        if(child==null||e.Y<80)Hover(Target(e.X*940/ClientSize.Width,e.Y*664/ClientSize.Height));
    }
    protected override void OnMouseLeave(EventArgs e){Hover(-1);}
    protected override void OnDeactivate(EventArgs e){open=false;recording=false;Invalidate();base.OnDeactivate(e);}
    void SelectOption(int index){
        Current[row].Index=index;open=false;UpdateBudget();Hover(row);Invalidate();
    }
    string status="",detail="";
    Process child;
    readonly Timer timer=new Timer { Interval=150 };
    // Only the bar repaints at animation speed. Keep process and log checks on the slow timer.
    readonly Timer animation=new Timer { Interval=16 };
    double barStart,barTarget,barChangedAt;
    bool rebuilding;
    internal static double InterpolateBar(double from,double to,double elapsedMs){
        double t=Math.Max(0,Math.Min(1,elapsedMs/300.0));
        return from+(to-from)*t*(2-t);
    }
    double BarWidth(double now){
        return InterpolateBar(barStart,barTarget,now-barChangedAt);
    }
    void DrawBar(Graphics g){
        double now=watch.Elapsed.TotalMilliseconds;
        Box(g,Color.FromArgb(57,53,68),70,355,800,12,6);
        if(percent<0){
            var saved=g.Save();
            g.TranslateTransform((float)(325*(1-Math.Cos(now/1000.0))),0);
            Box(g,coral,70,355,150,12,6);
            g.Restore(saved);
        }else{
            float width=(float)BarWidth(now);
            if(width<=0)return;
            var saved=g.Save();
            g.SetClip(new RectangleF(70,355,width,12),CombineMode.Intersect);
            Box(g,coral,70,355,Math.Max(12,(int)Math.Ceiling(width)),12,6);
            g.Restore(saved);
        }
    }
    readonly Stopwatch watch=new Stopwatch();

    bool started;
    public int Result;
    Option[] Current {get{return options[page];}}
    Option[] Quick {get{return options[0];}}
    bool Skip {get{return Quick[4].Index==1;}}
    // Query only the active display. Old, disconnected adapters can still have registry keys.
    [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Unicode)]
    struct Display {
        public int Size;
        [MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)] public string Name;
        [MarshalAs(UnmanagedType.ByValTStr,SizeConst=128)] public string Description;
        public int Flags;
        [MarshalAs(UnmanagedType.ByValTStr,SizeConst=128)] public string Id;
        [MarshalAs(UnmanagedType.ByValTStr,SizeConst=128)] public string Key;
    }
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]
    static extern bool EnumDisplayDevices(string name,int index,ref Display display,int flags);
    static long DisplayMemory(){
        try{
            var d=new Display(); d.Size=Marshal.SizeOf(d);
            for(int i=0;EnumDisplayDevices(null,i,ref d,0);i++){
                if((d.Flags&4)==0)continue;
                const string prefix=@"\Registry\Machine\";
                if(!d.Key.StartsWith(prefix,StringComparison.OrdinalIgnoreCase))return 0;
                object bytes=Microsoft.Win32.Registry.GetValue(@"HKEY_LOCAL_MACHINE\"+d.Key.Substring(prefix.Length),"HardwareInformation.qwMemorySize",null);
                return bytes is long?(long)bytes>>20:0;
            }
        }catch(System.Security.SecurityException){}catch(UnauthorizedAccessException){}catch(IOException){}
        return 0;
    }
    readonly long memory=DisplayMemory();
    internal static long Suggested(long mb,long console){
        if(mb<=0)return 0;
        if(mb>=10240)return console;
        return Math.Min(console,Math.Max(mb/3,Math.Min(1536,mb/2)));
    }
    void UpdateBudget(){
        var budget=options[3][0];
        long console=Quick[2].Index==0?6236:3977;
        long estimate=Suggested(memory,console);
        budget.Values[1]="Console  ·  "+console+" MB";
        budget.Values[2]=estimate==0?"Hardware auto":"Auto  ·  ~"+estimate+" MB";
        budget.Help=(memory>0?"Primary GPU "+(memory/1024.0).ToString("0.#")+" GiB. ":"")+
            "Console uses "+console+" MB. Auto uses the active GPU and live VRAM budget at startup. Estimates may change.";
    }
    public Sunset(string folder,string[] args)
    {
        here=folder;
        InitializeBindings();
        Icon=System.Drawing.Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        Text="ZonX"; StartPosition=FormStartPosition.CenterScreen;
        AutoScaleMode=AutoScaleMode.None; ClientSize=new Size(940,664);
        FormBorderStyle=FormBorderStyle.None; MaximizeBox=false;
        BackColor=dark; DoubleBuffered=true; KeyPreview=true;
        int savedBudget;
        var ini=Path.Combine(here,"options.ini");
        Quick[3].Index=2;
        if(File.Exists(ini)) foreach(string line in File.ReadLines(ini)){
            var kv=line.Split(';','#')[0].Split('=');
            if(kv.Length!=2)continue;
            string key=kv[0].Trim().ToLowerInvariant(), val=kv[1].Trim().ToLowerInvariant();
            if(key=="stream_budget" && int.TryParse(val,out savedBudget))options[3][0].Values[0]="Saved  ·  "+savedBudget+" MB";
            if(key=="frame_rate")Quick[3].Index=Math.Max(0,Array.IndexOf(Quick[3].Values,val));
            if(key=="amd_generation")Quick[1].Index=Math.Max(0,Array.IndexOf(new[]{"auto","rdna2","rdna3","rdna4"},val));
        }
        UpdateBudget();
        foreach(var o in options.SelectMany(x=>x))o.Initial=o.Index;
        var keep=new List<string>();
        foreach(string arg in args){
            switch(arg.ToLowerInvariant()){
                case "-seriess":Quick[2].Index=1;break;
                case "-noprewarm":Quick[4].Index=1;break;
                case "-intro":Quick[5].Index=1;break;
                case "-cpusample":options[3][4].Index=1;break;
                default:keep.Add(arg);break;
            }
        }
        UpdateBudget();
        passthrough=keep.ToArray();
        timer.Tick+=(s,e)=>TickLaunch();
        animation.Tick+=(s,e)=>{
            if(WindowState==FormWindowState.Minimized)return;
            if(percent<0||watch.Elapsed.TotalMilliseconds-barChangedAt<=350)
                Invalidate(new Rectangle(68*ClientSize.Width/940,353*ClientSize.Height/664,
                    805*ClientSize.Width/940+2,17*ClientSize.Height/664+2));
        };
        FormClosing+=(s,e)=>{if(child!=null&&!started&&!child.HasExited)e.Cancel=true;};
    }

    void LabelAt(Graphics g,string value,int x,int y,int w,int h,float size,Color color,bool bold=false,bool right=false,bool wrap=false){
        using(var font=new Font("Segoe UI",size,bold?FontStyle.Bold:FontStyle.Regular,GraphicsUnit.Pixel))
        using(var brush=new SolidBrush(color))
        using(var fmt=new StringFormat()){
            fmt.Alignment=right?StringAlignment.Far:StringAlignment.Near;
            fmt.LineAlignment=StringAlignment.Center;
            if(!wrap)fmt.FormatFlags=StringFormatFlags.NoWrap;
            fmt.Trimming=StringTrimming.EllipsisCharacter;
            g.DrawString(value,font,brush,new RectangleF(x,y,w,h),fmt);
        }
    }
    void Box(Graphics g,Color color,int x,int y,int w,int h,int radius=0){
        using(var brush=new SolidBrush(color)){
            if(radius==0){g.FillRectangle(brush,x,y,w,h);return;}
            using(var path=new GraphicsPath()){
                int d=radius*2;
                path.AddArc(x,y,d,d,180,90);path.AddArc(x+w-d,y,d,d,270,90);
                path.AddArc(x+w-d,y+h-d,d,d,0,90);path.AddArc(x,y+h-d,d,d,90,90);
                path.CloseFigure();g.FillPath(brush,path);
            }
        }
    }
    protected override void OnPaint(PaintEventArgs e){
        Graphics g=e.Graphics;g.SmoothingMode=SmoothingMode.AntiAlias;
        g.ScaleTransform(ClientSize.Width/940f,ClientSize.Height/664f);
        using(var shade=new LinearGradientBrush(new Rectangle(0,0,940,80),dark,Color.FromArgb(70,43,51),0f))
            g.FillRectangle(shade,0,0,940,80);
        LabelAt(g,"ZON",25,0,75,80,29,light,true);
        LabelAt(g,"X",89,0,32,80,29,coral,true);
        LabelAt(g,editing?"C O N T R O L L E R    M A P":"L A U N C H E R",148,0,350,80,12,muted,true);
        if(hover==40||hover==41)Box(g,hover==41?Color.FromArgb(167,57,54):Color.FromArgb(94,71,81),830+(hover-40)*48,18,48,44,7);
        using(var pen=new Pen(light,1.6f)){
            g.DrawLine(pen,847,40,861,40);
            if(child==null){g.DrawLine(pen,896,34,908,46);g.DrawLine(pen,896,46,908,34);}
        }
        if(editing){DrawEditor(g);return;}
        if(child!=null){
            LabelAt(g,status,68,207,800,70,34,light,true);
            LabelAt(g,detail,70,282,810,46,18,muted);
            DrawBar(g);
            LabelAt(g,watch.Elapsed.ToString(@"mm\:ss"),70,377,200,40,16,muted);
            LabelAt(g,percent<0?"Working…":percent+"%",620,377,250,40,16,coral,true,true);
            return;
        }
        Box(g,Color.FromArgb(15,16,24),0,80,208,512);
        for(int i=0;i<pages.Length;i++){
            int y=106+i*54;
            if(hover==20+i)Box(g,Color.FromArgb(43,42,55),12,y,184,47,7);
            if(i==page){Box(g,Color.FromArgb(53,34,40),12,y,184,47,7);Box(g,coral,12,y+5,3,37);}
            LabelAt(g,pages[i],30,y,160,47,16,i==page?coral:muted,true);
        }
        if(hover==32)Box(g,Color.FromArgb(43,42,55),12,328,184,47,7);
        LabelAt(g,"Key bindings",30,328,160,47,16,hover==32?coral:muted,true);
        if(page==0||page==2)EditorButton(g,32,"Edit key bindings   ›",708,98,199,44);
        LabelAt(g,pages[page],237,92,500,58,29,light,true);
        for(int i=0;i<Current.Length;i++){
            var o=Current[i];int y=156+i*51;bool sel=i==row;
            if(hover==i&&!sel)Box(g,Color.FromArgb(47,45,58),237,y,670,49,7);
            Color ink=sel?dark:light;
            if(sel)Box(g,coral,237,y,670,49,7);
            else Box(g,Color.FromArgb(49,48,61),247,y+49,650,1);
            LabelAt(g,o.Name+(o.Index!=o.Initial?"  *":""),250,y,345,49,17,ink,sel);
            LabelAt(g,o.Value,573,y,286,49,16,ink,true,true);
            using(var pen=new Pen(ink,2)){
                int dy=open&&sel?-5:5;
                g.DrawLines(pen,new[]{new Point(877,y+24-dy/2),new Point(883,y+24+dy/2),new Point(889,y+24-dy/2)});
            }
        }
        LabelAt(g,Current[hover>=0&&hover<Current.Length?hover:row].Help,244,466,664,65,16,muted,false,false,true);
        if(startupError.Length>0)LabelAt(g,startupError,243,531,672,55,15,gold,true,false,true);
        else if(Skip)LabelAt(g,"⚠  Skipping prewarm can cause stuttering and lower performance during play.",243,531,672,55,15,gold,true,false,true);
        Box(g,Color.FromArgb(52,49,63),0,592,940,1);
        if(hover==31)Box(g,Color.FromArgb(49,48,61),12,605,168,46,8);
        LabelAt(g,"Reset changes",28,603,165,48,16,muted,true);
        LabelAt(g,Quick[0].Value+"    /    "+Quick[1].Value+"    /    "+(Skip?"Skip prewarm":"Prewarm on"),205,603,505,48,14,Skip?gold:muted,false,true);
        Box(g,hover==30?gold:coral,735,605,172,46,8);
        LabelAt(g,"Launch game   ↗",756,605,150,46,17,dark,true);
        if(open){
            var o=Current[row];int y=PopupY;
            Box(g,Color.FromArgb(92,88,103),551,y-1,357,42*o.Values.Length+2,9);
            Box(g,Color.FromArgb(32,32,45),552,y,355,42*o.Values.Length,8);
            for(int i=0;i<o.Values.Length;i++){
                if(i==choice)Box(g,Color.FromArgb(76,48,53),556,y+2,347,38,5);
                LabelAt(g,o.Values[i],573,y,285,42,16,i==choice?coral:light,i==o.Index);
                if(i==o.Index)LabelAt(g,"✓",866,y,30,42,18,coral,true);
                y+=42;
            }
        }
    }
    void Change(int step){
        var o=Current[row];o.Index=(o.Index+o.Values.Length+step)%o.Values.Length;UpdateBudget();Invalidate();
    }
    protected override bool ProcessCmdKey(ref Message m,Keys key){
        if(child!=null)return true;
        if(editing){
            if(key==(Keys.Alt|Keys.F4))return base.ProcessCmdKey(ref m,key);
            if(recording)CaptureTrigger((int)(key&Keys.KeyCode));
            else if(key==Keys.Escape&&!dirty){editing=false;Invalidate();}
            return true;
        }
        if(open){
            int count=Current[row].Values.Length;
            if(key==Keys.Down||key==Keys.Up)choice=(choice+count+(key==Keys.Down?1:-1))%count;
            if(key==Keys.Enter||key==Keys.Space)SelectOption(choice);
            if(key==Keys.Escape||key==Keys.Tab)open=false;
            Invalidate();return true;
        }
        Hover(-1);
        switch(key){
            case Keys.Tab:case Keys.Shift|Keys.Tab:page=(page+(key==Keys.Tab?1:3))%4;row=0;break;
            case Keys.Down:row=(row+1)%Current.Length;break;
            case Keys.Up:row=(row+Current.Length-1)%Current.Length;break;
            case Keys.Left:Change(-1);break;
            case Keys.Right:case Keys.Space:Change(1);break;
            case Keys.Enter:BeginLaunch();break;
            case Keys.Escape:Close();break;
            default:return base.ProcessCmdKey(ref m,key);
        }
        Invalidate();return true;
    }
    protected override void OnKeyDown(KeyEventArgs e){
        if(editing&&recording){CaptureTrigger(e.KeyValue);e.SuppressKeyPress=true;return;}
        base.OnKeyDown(e);
    }
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern bool ReleaseCapture();
    [System.Runtime.InteropServices.DllImport("user32.dll")]
    static extern IntPtr SendMessage(IntPtr hwnd,int message,IntPtr wp,IntPtr lp);
    protected override void OnMouseDown(MouseEventArgs e){
        if(!recording&&e.Button==MouseButtons.Left&&e.Y*664/ClientSize.Height<80){
            int hit=Target(e.X*940/ClientSize.Width,e.Y*664/ClientSize.Height);
            if(hit==40)WindowState=FormWindowState.Minimized;
            else if(hit==41)Close();
            else {ReleaseCapture();SendMessage(Handle,0xA1,(IntPtr)2,IntPtr.Zero);}
            return;
        }
        if(child!=null)return;
        if(editing){EditorClick(e,e.X*940/ClientSize.Width,e.Y*664/ClientSize.Height);return;}
        if(e.Button!=MouseButtons.Left)return;
        int x=e.X*940/ClientSize.Width,y=e.Y*664/ClientSize.Height;
        int target=Target(x,y);
        if(open){
            if(target>=100)SelectOption(target-100);
            else {open=false;Hover(-1);Invalidate();}
            return;
        }
        if(target==32){OpenBindings();return;}
        if(target==30){Hover(-1);BeginLaunch();return;}
        if(target==31){foreach(var o in options.SelectMany(set=>set))o.Index=o.Initial;UpdateBudget();}
        if(target>=20&&target<24){page=target-20;row=0;}
        if(target>=0&&target<Current.Length){row=target;choice=Current[row].Index;open=true;}
        Invalidate();
    }
    // Each stage has its own event. The child never needs to open a file that the UI is reading.
    readonly System.Threading.EventWaitHandle[] signals=new System.Threading.EventWaitHandle[3];
    string startupError="";
    internal ProcessStartInfo Command(){
        var switches=new List<string>(passthrough);
        if(Quick[2].Index==1)switches.Add("-SeriesS");
        if(Skip)switches.Add("-NoPrewarm");
        if(Quick[5].Index==1)switches.Add("-Intro");
        if(options[3][4].Index==1)switches.Add("-CpuSample");
        var psi=new ProcessStartInfo {
            FileName="powershell.exe",WorkingDirectory=here,UseShellExecute=false,CreateNoWindow=true,
            Arguments="-NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File "+
                Launcher.Quote(Path.Combine(here,"bin","launch.ps1"))+" "+string.Join(" ",switches.Select(Launcher.Quote))
        };
        var env=psi.EnvironmentVariables;
        string token=Guid.NewGuid().ToString("N");
        int slot=0;
        foreach(string stage in new[]{"warming","starting","running"}){
            if(signals[slot]!=null)signals[slot].Dispose();
            signals[slot++]=new System.Threading.EventWaitHandle(false,System.Threading.EventResetMode.ManualReset,"ZonX-"+token+"-"+stage);
        }
        foreach(string key in env.Keys.Cast<string>().Where(k=>k.StartsWith("ZONX_UI_",StringComparison.OrdinalIgnoreCase)).ToArray())env.Remove(key);
        env["ZONX_UI_TOKEN"]=token;
        int mode=Quick[0].Index;
        env["ZONX_UI_CONTROLS"]=new[]{"auto","mnk","pad","pad","pad"}[mode];
        env["ZONX_UI_PROMPTS"]=new[]{"auto","keys","xbox","playstation","auto"}[mode];
        env["ZONX_UI_AMD_GEN"]=new[]{"auto","rdna2","rdna3","rdna4"}[Quick[1].Index];
        env["ZONX_UI_FRAME_RATE"]=Quick[3].Value;
        foreach(var o in options.Skip(1).SelectMany(a=>a)){
            if(o.Index==o.Initial||o.Key=="CpuSample")continue;
            string v=o.Value=="On"?"1":o.Value=="Off"?"0":o.Value;
            if(o.Key=="STREAM_BUDGET")v=o.Index==1?"title":"auto";
            if(o.Key=="PERF_OVERLAY")v=new[]{"","0","mini","medium"}[o.Index];
            env["ZONX_UI_"+o.Key]=v;
        }
        return psi;
    }
    void BeginLaunch(){
        if(child!=null)return;
        if(Skip && MessageBox.Show(this,"Skipping shader prewarm can cause stuttering and lower performance as shaders compile during play. Continue without prewarming?",
            "Skip shader prewarm?",MessageBoxButtons.YesNo,MessageBoxIcon.Warning,MessageBoxDefaultButton.Button2)!=DialogResult.Yes)return;
        if(Process.GetProcessesByName("larp").Length>0){MessageBox.Show(this,"ZonX is already running.");return;}
        try{
            startupError="";percent=-1;Result=0;phase=0;rebuilding=false;barStart=barTarget=barChangedAt=0;
            status="Preparing your session";detail=Quick[0].Value+"    /    "+Quick[1].Value;
            child=Process.Start(Command());watch.Restart();timer.Start();animation.Start();Invalidate();
        }catch(Exception ex){MessageBox.Show(this,ex.Message,Text);}
    }
    internal static bool ParseProgress(string text,out int pct,out string caption){
        double fraction;
        return ParsePipelineProgress(text,out pct,out caption,out fraction);
    }
    static bool ParsePipelineProgress(string text,out int pct,out string caption,out double fraction){
        pct=-1;caption="";fraction=0;
        var matches=Regex.Matches(text,@"prewarm: (\d+)/(\d+) pipelines(?: \((\d+) compiled, (\d+) cached, \d+ waiting\))?");
        if(matches.Count==0)return false;
        var m=matches[matches.Count-1];
        long done,total;
        if(!long.TryParse(m.Groups[1].Value,out done)||!long.TryParse(m.Groups[2].Value,out total)||total<=0||done>total)return false;
        fraction=(double)done/total;
        pct=(int)(100.0*done/total);
        caption=done.ToString("N0")+" of "+total.ToString("N0")+" pipelines";
        if(m.Groups.Count>4&&m.Groups[3].Success)caption+="    ·    "+m.Groups[3].Value+" compiled    ·    "+m.Groups[4].Value+" cached";
        return true;
    }
    void TickLaunch(){
        phase++;
        try{
            string state=signals[2].WaitOne(0)?"running":signals[1].WaitOne(0)?"starting":signals[0].WaitOne(0)?"warming":"";
            if(state=="running"){
                started=true;timer.Stop();animation.Stop();Close();return;
            }
            if(state=="starting"){
                status="Starting game";detail="Waiting for the game process";percent=-1;
            }
            if(state=="warming"){
                status=percent<0?"Prewarming shaders":"Preparing graphics pipelines";
                if(percent<0)detail=rebuilding?"Shader translator updated. Rebuilding the shader cache…":"Scanning shaders and checking the pipeline cache…";
                string log=Path.Combine(here,"logs","prewarm.log.err");
                if(File.Exists(log)&&phase%2==0){
                    using(var f=new FileStream(log,FileMode.Open,FileAccess.Read,FileShare.ReadWrite|FileShare.Delete)){
                        f.Position=Math.Max(0,f.Length-8192);
                        using(var reader=new StreamReader(f)){
                            int p;string line;
                            string tail=reader.ReadToEnd();double fraction;
                            rebuilding|=tail.Contains("translator build changed, pruned stale cache entries");
                            if(ParsePipelineProgress(tail,out p,out line,out fraction)){
                                if(barTarget!=800*fraction){
                                    double now=watch.Elapsed.TotalMilliseconds;
                                    barStart=BarWidth(now);barChangedAt=now;barTarget=800*fraction;
                                }
                                percent=p;detail=line;status="Preparing graphics pipelines";
                            }
                        }
                    }
                }
            }
        }catch(IOException){} // The script may be merging the prewarm log.
        if(child.HasExited){
            timer.Stop();animation.Stop();Result=child.ExitCode;
            if(Result==0||signals[2].WaitOne(0)){started=true;Close();return;}
            child.Dispose();child=null;
            startupError="Startup failed (exit "+Result+"). Check the game folder, options.ini and logs. Click Launch game to retry.";
        }
        Invalidate();
    }
    protected override void Dispose(bool disposing){
        if(disposing){
            timer.Dispose();animation.Dispose();
            if(Icon!=null){var mark=Icon;Icon=null;mark.Dispose();}
            if(child!=null)child.Dispose();
            foreach(var signal in signals)if(signal!=null)signal.Dispose();
        }
        base.Dispose(disposing);
    }
}
