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

// Launcher overrides are separate from options.ini and the game's F10 settings.
sealed partial class ZonXForm : Form
{
    sealed class Option
    {
        public string Name, Key, Help;
        public string[] Values, Tokens;
        public bool IsSwitch {get{return Tokens.Length==2&&Tokens[0]=="On"&&Tokens[1]=="Off";}}
        public int Saved;
        public int Index, Initial;
        public string Value { get { return Values[Index]; } }
        public Option(string name,string key,string values,string help) {
            Name=name; Key=key; Values=values.Split('|'); Help=help;
            Tokens=(string[])Values.Clone();
        }
    }

    const int DisplayPage=1,PerformancePage=3,InputPage=5,AdvancedPage=6;
    const int NavStep=47;
    readonly string[] pages={"Quick setup","Display","Graphics","Performance","HUD & camera","Controls & tools","Advanced"};
    readonly Option[][] options={
        new[]{
            new Option("Input method","CONTROLS","Automatic|Mouse & keyboard|Xbox controller|PlayStation controller|Gamepad (auto icons)","Choose gameplay controls and button icons. Mouse and keyboard always work in F10."),
            new Option("AMD GPU generation","AMD_GEN","Auto|RDNA 2|RDNA 3|RDNA 4","Auto detects your GPU. RX 6000 uses RDNA 2, RX 7000 uses RDNA 3 and RX 9000 uses RDNA 4."),
            new Option("Console profile","SeriesS","Series X|Series S","Choose the console profile."),
            new Option("Base FPS limit","FRAME_RATE","30|40|60|120|240","Limits the frames the game renders each second. Frame generation can increase the displayed FPS."),
            new Option("Shader prewarm","NoPrewarm","Prewarm before play|Skip prewarm","Prepare shaders and pipelines before starting for smoother gameplay."),
            new Option("Intro video","Intro","Skip|Play","Play the intro video when the game starts.")
        },
        new[]{
            new Option("Output resolution","RESOLUTION","Default|1280x720|1664x936|1920x1080|2560x1080|2560x1440|2560x1600|3440x1440|3840x1080|3840x1200|3840x1600|3840x2160|5120x1440","Choose the resolution sent to your monitor."),
            new Option("Render resolution","UPSCALER_SCALE","Default|Native|Ultra quality|75%|Quality|Balanced|Performance|Ultra performance","Choose how many pixels the game renders before upscaling. Native keeps the full resolution."),
            new Option("Sharpening","SHARPENING","Default|0|0.1|0.2|0.3|0.4|0.5|0.6|0.7|0.8|0.9|1","Higher values sharpen edges. Zero disables sharpening."),
            new Option("HDR10 output","HDR","Default|On|Off","Enable HDR10 on a compatible display."),
            new Option("Exposure","EXPOSURE","Default|-2.0|-1.5|-1.0|-0.5|0.0|0.5|1.0|1.5|2.0","Adjust picture brightness in stops. Zero keeps the original exposure.")
        },
        new[]{
            new Option("Texture detail","TEXTURE_DETAIL","Default|Full|1 level down|2 levels down","Lower texture detail to reduce video memory use."),
            new Option("Crowd density","CROWD_DENSITY","Default|0%|25%|50%|75%|100%|125%|150%","Adjust pedestrian density. Higher values can increase CPU load."),
            new Option("Traffic density","TRAFFIC_DENSITY","Default|0%|25%|50%|75%|100%|125%|150%","Adjust vehicle density relative to the game's normal traffic."),
            new Option("Depth of field","DEPTH_OF_FIELD","Default|On|Off","Experimental. Turn off to keep distant objects in focus. May require shader preparation."),
            new Option("Dark screen edges","DARK_EDGES","Default|On|Off","Experimental. Turn back on if you see square artifacts at the screen edges.")
        },
        new[]{
            new Option("Graphics profile","MFG_MODE","Off|FSR|DLSS",""),
            new Option("DLSS multiplier","MFG_RATE","1x|2x|3x|4x","1× uses upscaling alone. 2× to 4× use XeFG. OptiScaler uses DLSS on RTX and FSR on Radeon.") { Index=1 },
            new Option("FSR multiplier","MFG_FSR_RATE","2x|3x|4x","2× uses AMD frame generation with a separate HUD. 3× and 4× use XeFG through OptiScaler."),
            new Option("Upscaler","UPSCALER","Default|DLSS|FSR|XeSS|DittoSR|Off","Choose a supported upscaler. Off uses the game's own scaling and ignores the render resolution."),
            new Option("Frame generation method","FRAME_GENERATOR","Default|DLSS|FSR|XeSS|MVFG|Ditto","Choose which technology creates extra frames. Use Auto to let ZonX choose a compatible method."),
            new Option("Frame generation multiplier","FRAME_GENERATION","Default|Off|2x|3x|4x|5x|6x","At 2×, one extra frame is displayed per rendered frame. Higher values can increase latency."),
            new Option("FSR upscaler version","FSR_VERSION","Auto|3.1|4","Auto prefers FSR 3.1 on RDNA 1 and 2. Choose 4.x on supported hardware. This controls image scaling only."),
            new Option("FSR frame generation version","FSR_FG_VERSION","4.0.2|3.1.6","Only affects the FSR method. Keep the current version unless you see glitches."),
            new Option("Separate HUD for FSR","FSR_FG_UI","On|Off","Keeps text and HUD elements sharp when FSR generates extra frames."),
            new Option("AMD Anti-Lag 2","ANTILAG2","On|Off","Reduce input latency on supported hardware."),
            new Option("NVIDIA Reflex","REFLEX","Default|Off|On|Boost","Reduce latency on supported NVIDIA cards. Boost keeps clocks high.")
        },
        new[]{
            new Option("HUD placement","HUD_PLACEMENT","Default|Centered|Screen edges","Keep the HUD near the center or move it to the edges on wide screens."),
            new Option("HUD scale","HUD_SCALE","Default|50%|75%|100%|125%|150%","Adjust the size of the game's HUD."),
            new Option("Performance HUD at launch","PERF_OVERLAY","Saved setting|Off|Compact|Detailed","F9 cycles performance views while playing."),
            new Option("First-person FOV","FIRST_PERSON_FOV","Default|70|75|80|85|90|95|100|105|110|115|120","Set the first-person field of view in degrees."),
            new Option("Vehicle FOV","FIRST_PERSON_VEHICLE_FOV","Default|70|75|80|85|90|95|100|105|110|115|120","Set the first-person field of view while driving.")
        },
        new[]{
            new Option("Adaptive triggers","DS_TRIGGERS","On|Off","Enable adaptive triggers on compatible DualSense controllers."),
            new Option("Show cheats in F10","WORLD_MENU","On|Off","Adds the Cheats page to F10 for this launch. Use it to heal, clear a pursuit or spawn a vehicle.")
        },
        new[]{
            new Option("Stream budget","STREAM_BUDGET","Saved setting|Console default|Hardware suggestion",""),
            new Option("Direct GPU uploads","FEED_DIRECT","On|Off","Leave off if objects flicker. On writes directly to GPU memory when available.") { Index=1 },
            new Option("Storage workers","DSTORAGE_WORKERS","8|12|4","Choose the number of storage worker threads."),
            new Option("Graphics queue copies","COPY_ON_GRAPHICS","On|Off","Off uses the copy queue. Try On for transfer stalls and check for flicker.") { Index=1 },
            new Option("CPU sampling","CpuSample","Off|On","Collect diagnostic CPU samples at startup.")
        }
    };
    readonly string here;
    readonly string[] passthrough;
    readonly Color coral=Color.FromArgb(255,137,111),light=Color.FromArgb(249,247,246),
        muted=Color.FromArgb(189,186,202),dark=Color.FromArgb(19,20,30),gold=Color.FromArgb(255,202,143);
    int page,row,phase,percent=-1;
    int hover=-1,choice=-1;
    bool open;
    int RowStep {get{return Math.Min(51,315/Current.Length);}}
    int PopupY { get {
        int below=156+(row+1)*RowStep;
        int height=Current[row].Values.Length*42;
        return below+height>579 ? Math.Max(82,below-RowStep-3-height) : below;
    }}
    // Keep saved tokens separate from the text shown in rows and search results.
    // Read-only launch previews. Never write these values back as overrides.
    readonly Dictionary<string,string> inherited = new Dictionary<string,string>(StringComparer.OrdinalIgnoreCase) {
        {"HDR","Off"},{"EXPOSURE","0 EV"},{"FRAME_GENERATION","Off"},{"REFLEX","On"},
        {"TEXTURE_DETAIL","Full"},{"CROWD_DENSITY","100%"},{"TRAFFIC_DENSITY","100%"},
        {"HUD_PLACEMENT","Centered"},{"HUD_SCALE","100%"},{"FIRST_PERSON_VEHICLE_FOV","Match on foot"},
        {"DEPTH_OF_FIELD","On"},{"DARK_EDGES","On"},{"UPSCALER_SCALE","Performance"}
    };
    void ReadDisplayValues(){
        try{
            var path=Path.Combine(here,"data","7952987A","settings.ini");
            if(File.Exists(path))foreach(var line in File.ReadLines(path)){
                var bits=line.Split(';','#')[0].Split('=');
                if(bits.Length!=2)continue;
                string key=bits[0].Trim().ToUpperInvariant(),raw=bits[1].Trim();
                if(key=="UPSCALER_MODE")key="UPSCALER_SCALE";
                if(key=="UPSCALER_SHARPENING"){
                    key="SHARPENING";
                    if(raw.Equals("off",StringComparison.OrdinalIgnoreCase))raw="0";
                }
                var setting=options.SelectMany(group=>group).FirstOrDefault(o=>o.Key==key);
                if(setting==null||raw.Length==0||raw=="default")continue;
                var match=setting.Tokens.Skip(1).FirstOrDefault(v=>v.Equals(raw,StringComparison.OrdinalIgnoreCase));
                if(match!=null)inherited[key]=match;
            }
        }catch(IOException){}catch(UnauthorizedAccessException){}
    }
    string DisplayValue(Option o,int i){
        if(o.Key=="MFG_MODE")return new[]{"Custom","FSR","DLSS + OptiScaler"}[i];
        if(o.Key=="MFG_FSR_RATE")return new[]{"2×  ·  AMD","3×  ·  XeFG","4×  ·  XeFG"}[i];
        if(o.Key=="FSR_VERSION"&&i==2)return "4.x";
        if(o.Key=="MFG_RATE")return i==0?"1×  ·  Upscaling only":o.Values[i].Replace("x","×");
        if(o.Tokens[i]=="Default"){
            string value;
            if(!inherited.TryGetValue(o.Key,out value))return "Automatic";
            if(o.Key=="FRAME_GENERATION"&&(value=="5x"||value=="6x")&&Effective(Multi[4])!="MVFG")value="4x";
            string preview=o.Key=="RESOLUTION"?value.Replace("x"," × "):value;
            return "Auto  ·  "+preview;
        }
        if(o.Key=="FRAME_RATE")return o.Values[i]+" FPS";
        if(o.Key=="RESOLUTION")return o.Values[i].Replace("x"," × ");
        if(o.Key=="NoPrewarm")return i==0?"Prepare before play":"Skip preparation";
        if(o.Key=="SeriesS")return i==0?"Xbox Series X":"Xbox Series S";
        if(o.Key=="AMD_GEN"&&i==0)return "Detect automatically";
        return o.Values[i];
    }
    bool searching,changedOnly;
    string query="";
    int match;
    List<Option> Matches(){
        var words=query.Split(new[]{' '},StringSplitOptions.RemoveEmptyEntries);
        return options.SelectMany(group=>group).Where(o=>{
            if(!Available(o))return false;
            if(changedOnly && o.Saved==o.Initial)return false;
            string tags=o.Name+" "+o.Key.Replace('_',' ')+" "+o.Help+" "+DisplayValue(o,o.Index);
            return words.All(word=>tags.IndexOf(word,StringComparison.OrdinalIgnoreCase)>=0);
        }).OrderByDescending(o=>o.Name.StartsWith(query,StringComparison.OrdinalIgnoreCase)).ToList();
    }
    int MatchStart(int count){return Math.Max(0,Math.Min(match-2,count-6));}
    void FindSetting(bool changed=false){
        changedOnly=changed;
        open=false;searching=true;match=0;query="";Hover(-1);Invalidate();
    }
    void PickMatch(int index){
        var found=Matches();
        if(index<0||index>=found.Count)return;
        SelectPage(Array.FindIndex(options,a=>a.Contains(found[index])));
        row=Array.IndexOf(Current,found[index]);
        searching=false;Hover(-1);Invalidate();
    }
    void SelectPage(int n){page=n;row=0;open=false;Hover(-1);Invalidate();}
    void DrawSearch(Graphics g){
        var found=Matches();
        Box(g,Color.FromArgb(174,9,10,17),0,80,940,584);
        Box(g,Color.FromArgb(37,36,49),198,88,606,477,14);
        LabelAt(g,changedOnly?"Custom settings":"Find a setting",221,98,315,38,19,light,true);
        LabelAt(g,found.Count+(found.Count==1?" result":" results"),577,98,147,38,14,muted,false,true);

        LabelAt(g,"Enter to go to a setting    ·    ↑ ↓ or scroll to browse",222,510,551,42,14,muted);
        int start=MatchStart(found.Count);
        if(found.Count==0)LabelAt(g,changedOnly&&query.Length==0?"All settings are at their defaults.":"No matches. Try a shorter search.",221,153,548,50,16,muted);
        for(int i=start;i<Math.Min(start+6,found.Count);i++){
            int y=146+(i-start)*59;
            var o=found[i];
            int p=Array.FindIndex(options,a=>a.Contains(o));
            if(match==i||hover==200+i)Box(g,Color.FromArgb(74,49,54),211,y,580,55,7);
            LabelAt(g,o.Name,223,y+2,326,29,16,match==i?gold:light,true);
            LabelAt(g,pages[p],223,y+28,325,23,13,muted);
            LabelAt(g,DisplayValue(o,o.Index),554,y,218,54,14,light,false,true);
        }
    }
    int Target(int x,int y){
        if(child==null&&!editing&&x>=390&&x<799&&y>=18&&y<63)return 34;
        if(searching&&y>=80){
            var found=Matches();
            int i=MatchStart(found.Count)+(y-146)/59;
            return x>=211&&x<=791&&y>=146&&y<500&&i<found.Count?200+i:36;
        }
        if(!open&&!editing&&saveError.Length==0&&startupError.Length==0&&x>=746&&x<905&&y>=537&&y<578&&Current[row].Saved!=Current[row].Initial)return 35;
        if(y<80&&!recording)return y>=18&&y<62&&x>=830&&x<926?(x<878?40:child==null?41:-1):-1;
        if(editing)return EditorTarget(x,y);
        if(!open&&x>=12&&x<196&&y>=490&&y<537)return 32;
        if(!open&&x>=12&&x<196&&y>=539&&y<588)return 37;
        if(!open&&page==0&&x>=460&&x<698&&y>=98&&y<=142)return 33;
        if(!open&&(page==0||page==InputPage)&&x>=708&&x<=907&&y>=98&&y<=142)return 32;
        if(open)return x>=552&&x<=907&&y>=PopupY&&y<PopupY+Current[row].Values.Length*42?100+(y-PopupY)/42:-1;
        if(x>=735&&x<=907&&y>=605&&y<=651)return 30;
        if(x>=12&&x<195&&y>=603&&y<652)return 31;
        if(x>=12&&x<196&&y>=106&&y<106+pages.Length*NavStep)return 20+(y-106)/NavStep;
        if(x>=237&&x<=907&&y>=156&&y<156+Current.Length*RowStep)return (y-156)/RowStep;
        return -1;
    }
    void Hover(int target){
        if(hover==target)return;
        hover=target;
        if(open&&target>=100&&target<200)choice=target-100;
        Cursor=target<0?Cursors.Default:Cursors.Hand;
        Invalidate();
    }
    protected override void OnMouseMove(MouseEventArgs e){
        if(child==null||e.Y<80)Hover(Target(e.X*940/ClientSize.Width,e.Y*664/ClientSize.Height));
    }
    protected override void OnMouseWheel(MouseEventArgs e){
        if(editing||child!=null||e.Delta==0){base.OnMouseWheel(e);return;}
        int step=e.Delta>0?-1:1;
        if(searching){match=Math.Max(0,Math.Min(Matches().Count-1,match+step));}
        else if(open){choice=Math.Max(0,Math.Min(Current[row].Values.Length-1,choice+step));}
        else {row=Math.Max(0,Math.Min(Current.Length-1,row+step));}
        Hover(-1);Invalidate();
    }
    protected override void OnMouseLeave(EventArgs e){Hover(-1);}
    protected override void OnDeactivate(EventArgs e){searching=false;open=false;recording=false;Invalidate();base.OnDeactivate(e);}
    void SelectOption(int index,bool reset=false){
        var o=Current[row];
        o.Index=index;
        o.Saved=reset?o.Initial:index;
        open=false;
        SavePreferences();
        UpdatePreviews();Hover(row);Invalidate();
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
    Option[][] visible;
    Option[] Current {get{return visible[page];}}
    Option[] Multi {get{return options[PerformancePage];}}
    bool MultiOn {get{return Multi[0].Index!=0;}}
    bool DlssProfile {get{return Multi[0].Value=="DLSS";}}
    int MultiRate {get{return DlssProfile?Multi[1].Index+1:Multi[2].Index+2;}}
    bool NativeFsr {get{return MultiOn&&!DlssProfile&&MultiRate==2;}}
    string MultiSummary {get{return NativeFsr?"FSR 2×  ·  AMD":MultiRate==1?"DLSS  ·  Upscaling only":Multi[0].Value+"  →  XeFG "+MultiRate+"×";}}
    bool Available(Option o){
        switch(o.Key){
            case "MFG_RATE":return DlssProfile;
            case "MFG_FSR_RATE":return MultiOn&&!DlssProfile;
            case "UPSCALER":case "FRAME_GENERATION":case "FRAME_GENERATOR":return !MultiOn;
            case "FSR_VERSION":return NativeFsr||(!MultiOn&&Effective(Multi[3])=="FSR");
            case "FSR_FG_UI":return !MultiOn&&Effective(Multi[4])=="FSR";
            case "FSR_FG_VERSION":return NativeFsr||(!MultiOn&&Effective(Multi[4])=="FSR");
            case "REFLEX":return !MultiOn||NativeFsr;
            default:return true;
        }
    }
    string Effective(Option o){
        string saved;
        return o.Index==0&&inherited.TryGetValue(o.Key,out saved)?saved:o.Value;
    }
    void DrawMulti(Graphics g){
        if(!MultiOn)return;
        if(Current.Length>3){
            LabelAt(g,MultiSummary,517,97,389,45,16,gold,true,true);
            return;
        }
        int dy=(Current.Length-2)*RowStep;
        Box(g,Color.FromArgb(34,33,47),237,282+dy,670,137,9);
        LabelAt(g,MultiSummary,257,296+dy,300,40,20,light,true);
        LabelAt(g,MultiRate==1?"Frame generation off":"1 game frame + "+(MultiRate-1)+" generated",556,297+dy,330,38,15,muted,false,true);
        int step=636/MultiRate;
        for(int i=0;i<MultiRate;i++){
            int x=257+i*step;
            Box(g,i==0?coral:Color.FromArgb(80,65,66),x,348+dy,step-7,49,6);
            string label=i==0?"Game frame":"Generated "+i;
            LabelAt(g,label,x,348+dy,step-7,49,15,i==0?dark:gold,true,center:true);
        }
    }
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
    string PreferencesPath {get{return Path.Combine(here,"launcher.ini");}}
    string saveError="";
    void LoadPreferences(){
        var byKey=options.SelectMany(group=>group).ToDictionary(o=>o.Key,StringComparer.OrdinalIgnoreCase);
        foreach(var o in byKey.Values)o.Initial=o.Saved=o.Index;
        if(!File.Exists(PreferencesPath))return;
        try{
            foreach(string line in File.ReadAllLines(PreferencesPath)){
                var pair=line.Split('=');
                Option o;
                if(pair.Length!=2||!byKey.TryGetValue(pair[0].Trim(),out o))continue;
                string token=pair[1].Trim();
                if(o.Key=="MFG_RATE"&&(token=="5x"||token=="6x"||token=="5X"||token=="6X"))token="4x";
                if(o.Key=="MFG_MODE"){
                    if(token=="FSR 4"||token=="FSR 3 MFG"||token=="FSR + XeFG"||token=="XeFG")token="FSR";
                    if(token=="DLSS MFG"||token=="DLSS + XeFG")token="DLSS";
                }
                int index=Array.FindIndex(o.Tokens,t=>t.Equals(token,StringComparison.OrdinalIgnoreCase));
                if(index>=0)o.Index=o.Saved=index;
            }
        }catch(Exception ex){saveError="Cannot read launcher.ini. "+ex.Message;}
    }
    void SavePreferences(){
        string path=PreferencesPath,temp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
        try{
            var lines=options.SelectMany(group=>group).Where(o=>o.Saved!=o.Initial)
                .Select(o=>o.Key+"="+o.Tokens[o.Saved]);
            File.WriteAllLines(temp,lines,new UTF8Encoding(false));
            if(File.Exists(path))File.Replace(temp,path,null);
            else File.Move(temp,path);
            saveError="";
        }catch(Exception ex){
            saveError="Settings not saved. "+ex.Message;
            try{File.Delete(temp);}catch(IOException){}catch(UnauthorizedAccessException){}
        }
    }
    static readonly string[] scales={"","1","0.77","0.75","0.6666666666666666","0.58","0.5","0.3333333333333333"};
    static int RenderSide(int pixels,double scale){
        return (int)Math.Round(pixels*scale/16,MidpointRounding.AwayFromZero)*16;
    }
    void UpdatePreviews(){
        Multi[0].Help=new[]{
            "Choose the upscaler and frame generator below, or select FSR or DLSS for a preset. Each profile remembers its own settings.",
            "FSR upscales the image. Choose 2× for AMD frame generation or 3× and 4× for XeFG.",
            "OptiScaler uses DLSS upscaling on RTX and FSR upscaling on Radeon. Choose 1× for upscaling alone or 2× through 4× for XeFG."
        }[Multi[0].Index];
        var output=options[DisplayPage][0];
        var render=options[DisplayPage][1];
        var multiplier=Multi[5];
        multiplier.Values=Effective(Multi[4])=="MVFG"?multiplier.Tokens:multiplier.Tokens.Take(5).ToArray();
        multiplier.Index=Math.Min(multiplier.Saved,multiplier.Values.Length-1);
        visible=options.Select(group=>group.Where(Available).ToArray()).ToArray();
        row=Math.Min(row,Current.Length-1);
        string resolution=output.Value;
        if(output.Index==0)inherited.TryGetValue("RESOLUTION",out resolution);
        var size=(resolution??"").Split('x');
        for(int i=1;i<scales.Length;i++){
            double scale=double.Parse(scales[i],System.Globalization.CultureInfo.InvariantCulture);
            string estimateText=scale==1.0||size.Length!=2 ? Math.Round(scale*100)+"%" :
                "~"+RenderSide(int.Parse(size[0]),scale)+" × "+RenderSide(int.Parse(size[1]),scale);
            render.Values[i]=render.Tokens[i]+"  ·  "+estimateText;
        }
        var budget=options[AdvancedPage][0];
        long console=Quick[2].Index==0?6236:3977;
        long estimate=Suggested(memory,console);
        budget.Values[1]="Console  ·  "+console+" MB";
        budget.Values[2]=estimate==0?"Hardware auto":"Auto  ·  ~"+estimate+" MB";
        budget.Help=(memory>0?"Primary GPU "+(memory/1024.0).ToString("0.#")+" GiB. ":"")+
            "Console uses "+console+" MB. Auto uses the active GPU and live VRAM budget at startup. Estimates may change.";
    }
    public ZonXForm(string folder,string[] args)
    {
        here=folder;
        InitializeBindings();
        Icon=System.Drawing.Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        Text=Launcher.Title; StartPosition=FormStartPosition.CenterScreen;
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
            if(key=="upscaler_scale"&&Regex.IsMatch(val,@"^(0?\.\d+|1(\.0+)?)$")){
                double scale;
                if(double.TryParse(val,System.Globalization.NumberStyles.Float,System.Globalization.CultureInfo.InvariantCulture,out scale))
                    inherited["UPSCALER_SCALE"]=Math.Round(scale*100)+"%";
            }
            if(key=="stream_budget"){
                var budget=options[AdvancedPage][0];
                if(val=="6236")budget.Values[0]="Auto below 10 GiB";
                else if(val=="auto")budget.Values[0]="Saved  ·  Auto";
                else if(val=="title")budget.Values[0]="Saved  ·  Console";
                else if(int.TryParse(val,out savedBudget))budget.Values[0]="Saved  ·  "+savedBudget+" MB";
            }
            if(key=="frame_rate")Quick[3].Index=Math.Max(0,Array.IndexOf(Quick[3].Values,val));
            if(key=="amd_generation")Quick[1].Index=Math.Max(0,Array.IndexOf(new[]{"auto","rdna2","rdna3","rdna4"},val));
        }
        ReadDisplayValues();
        LoadPreferences();
        // Shortcut flags affect this window only unless the player changes the row.
        var keep=new List<string>();
        foreach(string arg in args){
            switch(arg.ToLowerInvariant()){
                case "-seriesx":Quick[2].Index=0;break;
                case "-seriess":Quick[2].Index=1;break;
                case "-noprewarm":Quick[4].Index=1;break;
                case "-intro":Quick[5].Index=1;break;
                case "-cpusample":options[AdvancedPage][4].Index=1;break;
                default:keep.Add(arg);break;
            }
        }
        UpdatePreviews();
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

    void LabelAt(Graphics g,string value,int x,int y,int w,int h,float size,Color color,bool bold=false,bool right=false,bool wrap=false,bool center=false){
        using(var font=new Font("Segoe UI",size,bold?FontStyle.Bold:FontStyle.Regular,GraphicsUnit.Pixel))
        using(var brush=new SolidBrush(color))
        using(var fmt=new StringFormat()){
            fmt.Alignment=center?StringAlignment.Center:right?StringAlignment.Far:StringAlignment.Near;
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
        LabelAt(g,Launcher.Version,121,2,43,80,15,muted,true);
        LabelAt(g,editing?"C O N T R O L L E R    M A P":"L A U N C H E R",174,0,210,80,12,muted,true);
        if(hover==40||hover==41)Box(g,hover==41?Color.FromArgb(167,57,54):Color.FromArgb(94,71,81),830+(hover-40)*48,18,48,44,7);
        using(var pen=new Pen(light,1.6f)){
            g.DrawLine(pen,847,40,861,40);
            if(child==null){g.DrawLine(pen,896,34,908,46);g.DrawLine(pen,896,46,908,34);}
        }
        if(editing){DrawEditor(g);return;}
        if(child==null){
            Box(g,searching?coral:Color.FromArgb(80,67,81),390,18,409,44,9);
            Box(g,Color.FromArgb(29,28,40),391,19,407,42,8);
            using(var pen=new Pen(searching?coral:muted,1.8f)){
                g.DrawEllipse(pen,406,31,13,13);g.DrawLine(pen,417,42,424,49);
            }
            LabelAt(g,searching?query+"|":"Find a setting",435,18,274,44,16,searching?light:muted);
            LabelAt(g,searching?"Esc":"Ctrl + F",711,18,72,44,13,muted,true,true);
        }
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
            int y=106+i*NavStep;
            if(hover==20+i)Box(g,Color.FromArgb(43,42,55),12,y,184,44,7);
            if(i==page){Box(g,Color.FromArgb(53,34,40),12,y,184,44,7);Box(g,coral,12,y+5,3,34);}
            LabelAt(g,pages[i],30,y,160,44,16,i==page?coral:muted,true);
        }
        if(hover==32)Box(g,Color.FromArgb(43,42,55),12,490,184,47,7);
        LabelAt(g,"Key bindings",30,490,160,47,16,hover==32?coral:muted,true);
        if(page==0){
            var output=options[DisplayPage][0];
            string caption=output.Index==0?"Display settings":"Resolution  ·  "+output.Value;
            EditorButton(g,33,caption+"   ›",460,98,238,44,true);
        }
        if(page==0||page==InputPage)EditorButton(g,32,"Edit key bindings   ›",708,98,199,44);
        LabelAt(g,pages[page],237,92,500,58,29,light,true);
        if(page==PerformancePage)DrawMulti(g);
        for(int i=0;i<Current.Length;i++){
            var o=Current[i];int y=156+i*RowStep,h=RowStep-2,mid=y+h/2,pad=h<40?3:5;bool sel=i==row;
            if(hover==i&&!sel)Box(g,Color.FromArgb(47,45,58),237,y,670,h,7);
            Color ink=sel?gold:light;
            if(sel){
                Box(g,Color.FromArgb(61,42,50),237,y,670,h,7);
                Box(g,coral,237,y+pad,4,h-2*pad,2);
            } else if(hover!=i)Box(g,Color.FromArgb(29,30,43),237,y,670,h,7);
            LabelAt(g,o.Name,253,y,302,h,16,sel?light:muted,true);
            var field=sel?Color.FromArgb(86,55,58):Color.FromArgb(44,44,60);
            if(o.IsSwitch){
                bool on=o.Index==0;
                LabelAt(g,o.Value,629,y,197,h,15,ink,true,true);
                Box(g,on?coral:Color.FromArgb(90,89,109),840,mid-12,49,25,12);
                using(var brush=new SolidBrush(Color.White))g.FillEllipse(brush,on?867:843,mid-9,19,19);
                continue;
            }
            Box(g,field,551,y+pad,350,h-2*pad,6);
            LabelAt(g,DisplayValue(o,o.Index),577,y,280,h,15,ink,true,true);
            using(var pen=new Pen(sel?coral:muted,1.8f)){
                int dy=open&&sel?-5:5;
                g.DrawLines(pen,new[]{new Point(873,mid-dy/2),new Point(879,mid+dy/2),new Point(885,mid-dy/2)});
            }
        }
        var highlighted=Current[hover>=0&&hover<Current.Length?hover:row];
        Box(g,Color.FromArgb(40,40,53),237,471,670,1);
        string detailText=highlighted.Help;
        if(highlighted.Tokens[0]=="Default"&&highlighted.Index==0)detailText+="  Auto follows your existing settings.";
        LabelAt(g,detailText,243,477,662,54,15,light,false,false,true);
        if(saveError.Length>0)LabelAt(g,saveError,243,531,672,55,15,gold,true,false,true);
        else if(startupError.Length>0)LabelAt(g,startupError,243,531,672,55,15,gold,true,false,true);
        else {
            if(page==DisplayPage)
                LabelAt(g,"Choose upscaling and frame generation in Performance.",243,531,494,55,14,gold,true,false,true);
            else if(page==AdvancedPage)LabelAt(g,"Only change advanced settings if you understand what they do.",243,531,494,55,14,gold,true,false,true);
            else if(Skip)LabelAt(g,"Skipping shader preparation can cause stuttering.",243,531,494,55,14,gold,true,false,true);
            else LabelAt(g,"Enter to choose   ·   Tab to change section   ·   Ctrl + Enter to play",243,531,501,55,14,muted);
            if(Current[row].Saved!=Current[row].Initial)
                EditorButton(g,35,"Reset this setting",746,537,159,41);
        }
        Box(g,Color.FromArgb(52,49,63),0,592,940,1);
        if(hover==31)Box(g,Color.FromArgb(49,48,61),12,605,168,46,8);
        LabelAt(g,"Reset launcher",22,603,172,48,15,muted,true);
        int overrides=options.SelectMany(a=>a).Count(o=>Available(o)&&o.Initial!=o.Saved);
        Box(g,hover==37?Color.FromArgb(65,46,54):Color.FromArgb(39,38,51),12,539,184,49,7);
        LabelAt(g,"›",173,539,22,44,21,coral,true);
        LabelAt(g,overrides==1?"1 custom setting":overrides+" custom settings",23,538,149,32,14,light);
        if(saveError.Length==0)LabelAt(g,"Saved automatically",23,563,150,20,12,muted);
        LabelAt(g,Quick[0].Value+"    /    "+Quick[1].Value+"    /    "+(Skip?"Skip prewarm":"Prewarm on"),205,603,505,48,14,Skip?gold:muted,false,true);
        Box(g,hover==30?gold:coral,735,605,172,46,8);
        LabelAt(g,"Launch game   ↗",756,605,150,46,17,dark,true);
        if(open){
            var o=Current[row];int y=PopupY;
            Box(g,Color.FromArgb(120,9,9,15),0,80,940,584);
            Box(g,Color.FromArgb(92,88,103),551,y-1,357,42*o.Values.Length+2,9);
            Box(g,Color.FromArgb(32,32,45),552,y,355,42*o.Values.Length,8);
            for(int i=0;i<o.Values.Length;i++){
                if(i==choice)Box(g,Color.FromArgb(76,48,53),556,y+2,347,38,5);
                LabelAt(g,DisplayValue(o,i),573,y,285,42,16,i==choice?coral:light,i==o.Index);
                if(i==o.Index)LabelAt(g,"✓",866,y,30,42,18,coral,true);
                y+=42;
            }
        }
        if(searching)DrawSearch(g);
    }
    void Change(int step){
        var o=Current[row];SelectOption((o.Index+o.Values.Length+step)%o.Values.Length);
    }
    protected override bool ProcessCmdKey(ref Message m,Keys key){
        if(child!=null)return true;
        if(editing){
            if(key==(Keys.Alt|Keys.F4))return base.ProcessCmdKey(ref m,key);
            if(recording)CaptureTrigger((int)(key&Keys.KeyCode));
            else if(key==Keys.Escape&&!dirty){editing=false;Invalidate();}
            return true;
        }
        if(key==(Keys.Control|Keys.F)){FindSetting();return true;}
        if(key==(Keys.Control|Keys.M)){FindSetting(true);return true;}
        if(searching){
            int n=Matches().Count;
            if(key==Keys.Escape||key==Keys.Tab){searching=false;Hover(-1);}
            else if(key==Keys.Enter)PickMatch(match);
            else if((key==Keys.Down||key==Keys.Up)&&n>0)match=(match+n+(key==Keys.Down?1:-1))%n;
            else if(key==Keys.Back){if(query.Length>0)query=query.Substring(0,query.Length-1);match=0;}
            else if(key==(Keys.Alt|Keys.F4))return base.ProcessCmdKey(ref m,key);
            else if((key&Keys.Modifiers)==0||(key&Keys.Modifiers)==Keys.Shift){
                int code=(int)(key&Keys.KeyCode);
                if(query.Length<32&&((code>=65&&code<=90)||(code>=48&&code<=57)||code==32)){
                    query+=char.ToLowerInvariant((char)code);match=0;
                }
            }
            Invalidate();return true;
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
            case Keys.Tab:case Keys.Shift|Keys.Tab:page=(page+(key==Keys.Tab?1:pages.Length-1))%pages.Length;row=0;break;
            case Keys.Down:row=(row+1)%Current.Length;break;
            case Keys.Up:row=(row+Current.Length-1)%Current.Length;break;
            case Keys.Left:Change(-1);break;
            case Keys.Right:Change(1);break;
            case Keys.Space:case Keys.Enter:
                if(Current[row].IsSwitch)Change(1);
                else {choice=Current[row].Index;open=true;}
                break;
            case Keys.Back:SelectOption(Current[row].Initial,true);break;
            case Keys.Control|Keys.Enter:BeginLaunch();break;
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
            if(hit==34){if(!searching)FindSetting();else if(e.X*940/ClientSize.Width>=711){searching=false;Invalidate();}return;}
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
        if(searching){
            if(target>=200)PickMatch(target-200);
            else {searching=false;Hover(-1);Invalidate();}
            return;
        }
        if(target==37){FindSetting(true);return;}
        if(target==35){SelectOption(Current[row].Initial,true);return;}
        if(open){
            if(target>=100)SelectOption(target-100);
            else {open=false;Hover(-1);Invalidate();}
            return;
        }
        if(target==33){page=DisplayPage;row=0;Hover(-1);Invalidate();return;}
        if(target==32){OpenBindings();return;}
        if(target==30){Hover(-1);BeginLaunch();return;}
        if(target==31){foreach(var o in options.SelectMany(set=>set))o.Index=o.Saved=o.Initial;row=Math.Min(row,Current.Length-1);SavePreferences();UpdatePreviews();}
        if(target>=20&&target<20+pages.Length){SelectPage(target-20);return;}
        if(target>=0&&target<Current.Length){
            row=target;
            if(Current[row].IsSwitch)Change(1);
            else {choice=Current[row].Index;open=true;}
        }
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
        if(options[AdvancedPage][4].Index==1)switches.Add("-CpuSample");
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
        env["ZONX_UI_MFG_MENU"]="insert";
        if(MultiOn){
            env["ZONX_UI_MFG_MODE"]=Multi[0].Value.ToLowerInvariant();
            env["ZONX_UI_MFG_RATE"]=MultiRate.ToString();
            env["ZONX_UI_UPSCALER"]=Multi[0].Value.ToLowerInvariant();
        }
        foreach(var o in visible.Skip(1).SelectMany(a=>a)){
            if(o.Index==o.Initial||o.Key=="CpuSample"||o.Key.StartsWith("MFG_"))continue;
            string v=o.Tokens[o.Index].ToLowerInvariant();
            if(o.Tokens[0]!="Default")v=o.Value=="On"?"1":o.Value=="Off"?"0":o.Value;
            if(o.Key=="UPSCALER_SCALE")v=scales[o.Index];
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
        if(Process.GetProcessesByName("ZonX").Length>0){MessageBox.Show(this,"ZonX is already running.");return;}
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

