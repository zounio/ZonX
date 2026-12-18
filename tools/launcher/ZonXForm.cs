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
        public string Name, Key, Help, Sample, Group, Section, Alias, Custom;
        public string[] Values, Tokens;
        public bool InOptions {get{return Key=="SHADER"||Key=="AMD_GEN";}}
        public bool IsSwitch {get{return Tokens.Length==2&&Tokens[0]=="On"&&Tokens[1]=="Off";}}
        public int Saved;
        public int Index, Initial;
        public string Value { get { return Values[Index]; } }
        public Option(string name,string key,string values,string help,string sample=null) {
            Sample=sample;
            Name=name; Key=key; Values=values.Split('|'); Help=help;
            Tokens=(string[])Values.Clone();
        }
    }

    readonly string[] pages={"Play","Graphics","Controller","Performance","Advanced","Advanced Graphics"};
    readonly Option[][] options={
        new[]{
            new Option("Resolution","RESOLUTION","Default|1280x720|1664x936|1920x1080|2560x1080|2560x1440|2560x1600|3440x1440|3840x1080|3840x1200|3840x1600|3840x2160|5120x1440","Choose the resolution sent to your monitor."),
            new Option("Base FPS limit","FRAME_RATE","30|40|60|120|240","Limits the frames the game renders each second. Frame generation can increase the displayed FPS."),
            new Option("Input method","CONTROLS","Automatic|Mouse & keyboard|Xbox controller|PlayStation controller|Gamepad (auto icons)","Choose gameplay controls and button icons. Mouse and keyboard always work in F10."),
            new Option("Prewarm shaders","NoPrewarm","Prewarm before play|Skip prewarm","Prepare shaders and pipelines before starting for smoother gameplay."),
            new Option("Intro video","Intro","Skip|Play","Play the intro video when the game starts.")
        },
        new[]{
            new Option("Window mode","DISPLAY_MODE","Default|Borderless|Windowed",""),
            new Option("Resolution","RESOLUTION","Default|1280x720|1664x936|1920x1080|2560x1080|2560x1440|2560x1600|3440x1440|3840x1080|3840x1200|3840x1600|3840x2160|5120x1440","Choose the resolution sent to your monitor."),
            new Option("Sync interval","SYNC_INTERVAL","Default|1|2|3|4",""),
            new Option("HDR10 output","HDR","Default|On|Off","Enable HDR10 on a compatible display."),
            new Option("Gamma","GAMMA","Default|0|1|2|3|4|5|6|7|8|9|10|11|12|13|14|15|16|17|18|19|20|21|22|23|24|25|26|27|28|29|30",""),
            new Option("Exposure","EXPOSURE","Default|-2.0|-1.5|-1.0|-0.5|0.0|0.5|1.0|1.5|2.0","Adjust picture brightness in stops. Zero keeps the original exposure."),
            new Option("Motion blur","MOTION_BLUR","Default|On|Off",""),
            new Option("Upscaler","UPSCALER","Default|DLSS|FSR|XeSS|DittoSR|Off","Choose a supported upscaler. Off uses the game's own scaling and ignores the render resolution."),
            new Option("Upscaler mode","UPSCALER_SCALE","Default|Native|Ultra quality|75%|Quality|Balanced|Performance|Ultra performance","Choose how many pixels the game renders before upscaling. Native keeps the full resolution."),
            new Option("Sharpening","SHARPENING","Default|0|0.1|0.2|0.3|0.4|0.5|0.6|0.7|0.8|0.9|1","Higher values sharpen edges. Zero disables sharpening."),
            new Option("Frame generation multiplier","FRAME_GENERATION","Default|Off|2x|3x|4x|5x|6x","Auto follows F10. Keep ZonX frame generation off when using OptiScaler frame generation. OptiScaler has its own switch."),
            new Option("Frame generation method","FRAME_GENERATOR","Default|DLSS|FSR|XeSS|MVFG|Ditto","FSR and DittoSR support 2x. MVFG supports up to 6x. XeSS needs a restart. Available modes depend on hardware and installed libraries."),
            new Option("Console profile","SeriesS","Series X|Series S","Choose the console profile."),
            new Option("AMD Anti-Lag 2","ANTILAG2","On|Off","Reduce input latency on supported hardware."),
            new Option("NVIDIA Reflex","REFLEX","Default|Off|On|Boost","Reduce latency on supported NVIDIA cards. Boost keeps clocks high."),
            new Option("Supersampling","SUPERSAMPLE","Off|1.78x|2.25x|4x","Render above the selected output size and downsample. Higher settings use more GPU time and memory. Choose a resolution first."),
            new Option("DLSS model","DLSS_PRESET","M|K|L","Choose the NVIDIA DLSS preset for the next launch. M is the default."),
            new Option("Reflex frame limiter","REFLEX_LIMIT","Off|On","Pace frames at the base FPS limit on NVIDIA. Enabling this also turns on Reflex."),
            new Option("Graphics profiles","PROFILE_ACTION","Select slot|Save 1|Save 2|Save 3|Load 1|Load 2|Load 3","Save or load this page and the base FPS limit. Advanced Graphics and control bindings stay unchanged.")
        },
        new[]{
            new Option("Input method","CONTROLS","Automatic|Mouse & keyboard|Xbox controller|PlayStation controller|Gamepad (auto icons)","Choose gameplay controls and button icons. Mouse and keyboard always work in F10."),
            new Option("Button icons","PROMPTS","Match input|Use F10|Auto|Keys|Xbox|PlayStation","Use F10 to manage icons in game or choose a fixed style for every launch."),
            new Option("Mouse sensitivity","MOUSE_SENS","Default|0.25|0.5|0.75|1|1.25|1.5|2|3",""),
            new Option("Invert mouse Y","MOUSE_INVERT_Y","Default|On|Off",""),
            new Option("Adaptive triggers","DS_TRIGGERS","Default|On|Off","Enable adaptive triggers on compatible DualSense controllers."),
            new Option("Trigger intensity","DS_TRIGGER_STRENGTH","Default|Strong|Medium|Weak|Off",""),
            new Option("Light bar","DS_LIGHTBAR","Default|Dynamic|Blue|Red|Amber|Magenta|White|Off",""),
            new Option("Controller Haptics","DS_HAPTICS","Default|On|Off",""),
            new Option("Haptics gain","HAPTICS_GAIN_DB","Default|0|4|6|8|10|12|14","")
        },
        new[]{
            new Option("Performance HUD at launch","PERF_OVERLAY","Saved setting|Off|Compact|Detailed","F9 cycles performance views while playing."),
            new Option("Screen corner","PANEL_CORNER","Top left|Top right|Bottom left|Bottom right",""),
            new Option("Overlay scale","PANEL_SCALE","50|60|70|80|90|100|110|120|130|140|150",""),
            new Option("Background opacity","PANEL_OPACITY","0|10|25|35|50|65|75|85|95|100",""),
            new Option("Background color","PANEL_COLOR","Black|Plum|Graphite|Navy|Petrol|Forest|Wine|Violet|Brown|Midnight",""),
            new Option("Compact frame time & low","PANEL_SMALL_DETAIL","On|Off","Show frame time and the 1% low in Compact."),
            new Option("Compact sparkline","GRAPH_MINI","On|Off","Show the last 90 frames in Compact. Choose Line or Bars in Graph."),
            new Option("Trace style","GRAPH_STYLE","Line|Bars|Hidden",""),
            new Option("Frame history","GRAPH_HISTORY","90|120|150|180|240|300|360","Number of frames on the detailed graph."),
            new Option("Target line","GRAPH_TARGET","0|30|40|45|60|75|90|100|120|144|165|240","The dashed line marks the frame time needed for your FPS target."),
            new Option("Highlight slow frames","GRAPH_SPIKES","On|Off",""),
            new Option("Highlight above","GRAPH_LIMIT","6.9|8.3|10|11.1|13.3|16.7|20|25|33.3|40|50|100","Frames over this time use the slow frame color and count as hitches."),
            new Option("Trace color","GRAPH_COLOR","Aqua|Pink|White|Lime|Amber|Blue|Violet|Red",""),
            new Option("Slow frame color","GRAPH_SPIKE_COLOR","Aqua|Pink|White|Lime|Amber|Blue|Violet|Red",""),
            new Option("Target line color","GRAPH_TARGET_COLOR","Aqua|Pink|White|Lime|Amber|Blue|Violet|Red",""),
            new Option("Line thickness","GRAPH_THICKNESS","1|2|3|4","Applies to line graphs in both views."),
            new Option("Fill under line","GRAPH_FILL","0|10|20|30|40|50|60|80|100","Opacity of the shading under the detailed line graph."),
            new Option("Grid lines","GRAPH_GRID","On|Off",""),
            new Option("Peak marker","GRAPH_PEAK","On|Off","Label the slowest frame in the detailed graph."),
            new Option("Estimated output FPS","GRAPH_OUTPUT","On|Off","Shown when ZonX frame generation is active."),
            new Option("1% and 0.1% lows","GRAPH_LOWS","On|Off","Includes the slowest frame in the last minute."),
            new Option("GPU load","GRAPH_GPU","On|Off","","87%"),
            new Option("VRAM","GRAPH_VRAM","On|Off","","10.2 / 16 GB"),
            new Option("Pipelines & compiling","GRAPH_PIPELINES","On|Off","Show the pipeline count and pending compilation work.","12,548"),
            new Option("Median / peak","GRAPH_MEDIAN","On|Off","","16.7 / 34.2 ms"),
            new Option("Hitches","GRAPH_HITCHES","On|Off","Counts frames above the highlight threshold while slow frame highlighting is on.","3 / 180 frames"),
            new Option("Session time","GRAPH_SESSION","On|Off","","00:24:38"),
            new Option("Process CPU","GRAPH_CPU","On|Off","","32%"),
            new Option("Likely limit","GRAPH_LIMITER","On|Off","","GPU"),
            new Option("Private commit","GRAPH_PRIVATE","On|Off","","17.8 GB"),
            new Option("System commit","GRAPH_COMMIT","On|Off","","25.6 / 48 GB"),
            new Option("Commit headroom","GRAPH_HEADROOM","On|Off","","22.4 GB"),
            new Option("Shared GPU memory","GRAPH_SHARED","On|Off","","0.8 / 16 GB"),
            new Option("GPU load & copies","GRAPH_TRANSFER","On|Off","","87%  28 MB/frame"),
            new Option("VRAM incl. target","GRAPH_BUDGET","On|Off","Video memory in use, ZonX target and available budget.","10.2 / 14 / 16 GB"),
            new Option("Upscaler","GRAPH_UPSCALER","On|Off","","FSR"),
            new Option("Upscaler mode","GRAPH_MODE","On|Off","","Quality 1.50x"),
            new Option("Render / output","GRAPH_SIZE","On|Off","","1280x720 > 1920x1080"),
            new Option("Frame generation","GRAPH_FG","On|Off","Reports the active ZonX method and multiplier. OptiScaler runs separately.","FSR 2x"),
            new Option("Ray tracing","GRAPH_RT","On|Off","","On"),
            new Option("Denoiser","GRAPH_DENOISER","On|Off","","FSR RR"),
            new Option("Anti-Lag 2","GRAPH_ANTILAG","On|Off","","Off")
        },
        new[]{
            new Option("Shader math","SHADER","Ask on launch|Normal|Advanced",""),
            new Option("AMD RDNA generation","AMD_GEN","auto|rdna2|rdna3|rdna4",
                "Auto detects your GPU. RX 6000 uses RDNA 2, RX 7000 uses RDNA 3 and RX 9000 uses RDNA 4. Choose Auto to undo an override."),
            new Option("Crowd density","CROWD_DENSITY","Default|0%|25%|50%|75%|100%|125%|150%","Adjust pedestrian density. Higher values can increase CPU load."),
            new Option("Traffic density","TRAFFIC_DENSITY","Default|0%|25%|50%|75%|100%|125%|150%","Adjust vehicle density relative to the game's normal traffic."),
            new Option("Prewarm shaders","NoPrewarm","Prewarm before play|Skip prewarm","Prepare shaders and pipelines before starting for smoother gameplay."),
            new Option("Show cheats in F10","WORLD_MENU","On|Off","Adds the Cheats page to F10 for this launch. Use it to heal, clear a pursuit or spawn a vehicle.")
        }
    };
    Option Get(string key){return All.First(o=>o.Key==key);}
    IEnumerable<Option> All {get{return options.SelectMany(group=>group).Distinct();}}
    readonly string here;
    readonly string[] passthrough;
    readonly Color coral=Color.FromArgb(255,70,175),light=Color.FromArgb(252,248,255),
        muted=Color.FromArgb(197,189,215),dark=Color.FromArgb(16,14,25),gold=Color.FromArgb(94,244,239);
    int page,row,phase,percent=-1;
    int hover=-1,choice=-1;
    bool open;
    readonly Dictionary<string,string> inherited = new Dictionary<string,string>(StringComparer.OrdinalIgnoreCase) {
        {"SHARPENING","0"},{"MOTION_BLUR","Off"},{"HDR","Off"},{"EXPOSURE","0 EV"},{"REFLEX","Off"},{"GAMMA","15"},{"FRAME_GENERATION","Off"},
        {"CROWD_DENSITY","100%"},{"TRAFFIC_DENSITY","100%"},{"UPSCALER_SCALE","Performance"}
    };
    void ReadDisplayValues(){
        try{
            foreach(string filename in new[]{"menu_style.ini","settings.ini"}){
            var path=filename=="settings.ini"?QualitySource:Path.Combine(here,"data","7952987A",filename);
            if(File.Exists(path))foreach(var line in File.ReadLines(path)){
                var bits=line.Split(';','#')[0].Split('=');
                if(bits.Length!=2)continue;
                string key=bits[0].Trim().ToUpperInvariant(),raw=bits[1].Trim();
                if(key=="UPSCALER_MODE")key="UPSCALER_SCALE";
                // launch.ps1 sets these even when an older settings.ini says otherwise.
                if(key=="MOTION_BLUR"||key=="REFLEX"||key=="SHARPENING")continue;
                var setting=options.SelectMany(group=>group).FirstOrDefault(o=>o.Key==key);
                if(setting==null||raw.Length==0||raw=="default")continue;
                var match=setting.Tokens.Skip(1).FirstOrDefault(v=>v.Equals(raw,StringComparison.OrdinalIgnoreCase));
                if(match!=null)inherited[key]=match;
            }
            }
            var script=Path.Combine(here,"bin","launch.ps1");
            if(File.Exists(script))foreach(var line in File.ReadLines(script)){
                var m=Regex.Match(line,@"^\s*\$env:LARP_SHARPENING\s*=\s*['""]([0-9.]+)['""]");
                if(m.Success)inherited["SHARPENING"]=m.Groups[1].Value;
            }
        }catch(IOException){}catch(UnauthorizedAccessException){}
    }
    string DisplayValue(Option o,int i){
        if(o.Group!=null)return o.Values[i];
        if(o.Key=="AMD_GEN")return new[]{"Auto · Detect GPU","RDNA 2 · RX 6000","RDNA 3 · RX 7000","RDNA 4 · RX 9000"}[i];
        if(o.Tokens[i]=="Default"){
            string value;
            if(!inherited.TryGetValue(o.Key,out value))return "Automatic";
            if(o.Key=="CROWD_DENSITY"||o.Key=="TRAFFIC_DENSITY")return value;
            if(o.Key=="SHARPENING")return Math.Max(0,Array.IndexOf(o.Tokens,value)-1)*10+"%";
            string preview=o.Key=="RESOLUTION"?value.Replace("x"," × "):value;
            return "Auto  ·  "+preview;
        }
        if(o.Key=="PROMPTS"&&i==0)return "Match input";
        if(o.Key=="FRAME_RATE")return o.Values[i]+" FPS";
        if(o.Key=="RESOLUTION")return o.Values[i].Replace("x"," × ");
        if(o.Key=="NoPrewarm")return i==0?"Prepare before play":"Skip preparation";
        if(o.Key=="SeriesS")return i==0?"Xbox Series X":"Xbox Series S";
        if(o.Key=="SYNC_INTERVAL")return o.Values[i]+(i==1?" refresh":" refreshes");
        if(o.Key=="HAPTICS_GAIN_DB")return o.Values[i]+" dB";
        if(o.Key=="SHARPENING")return (i-1)*10+"%";
        if(o.Key=="EXPOSURE")return o.Values[i]+" EV";
        if(o.Key=="GRAPH_HISTORY")return o.Values[i]+" frames";
        if(o.Key=="GRAPH_TARGET")return i==0?"Off":o.Values[i]+" FPS";
        if(o.Key=="GRAPH_LIMIT")return o.Values[i]+" ms";
        if(o.Key=="PANEL_SCALE"||o.Key=="PANEL_OPACITY"||o.Key=="GRAPH_FILL")return o.Values[i]+"%";
        if(o.Key=="GRAPH_THICKNESS")return o.Values[i]+" px";
        return o.Values[i];
    }
    bool searching,changedOnly;
    string query="";
    int match;
    List<Option> Matches(){
        var words=query.Split(new[]{' '},StringSplitOptions.RemoveEmptyEntries);
        return All.Concat(quality.SelectMany(a=>a)).Where(o=>{
            if(changedOnly && o.Index==o.Initial && o.Custom==null)return false;
            string tags=o.Name+" "+o.Key.Replace('_',' ')+" "+o.Help+" "+DisplayValue(o,o.Index)+" "+o.Group;
            if(o.Group!=null)tags+=" advanced graphics quality";
            int perfIndex=Array.IndexOf(options[3],o);
            if(perfIndex>=0)tags+=" f9 performance "+perfNames[PerfSection(perfIndex)];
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
        var target=found[index];
        SelectPage(target.Group!=null?QualityPage:Array.FindIndex(options,a=>a.Contains(target)),false);
        if(page==QualityPage)qualityGroup=Array.IndexOf(qualityNames,target.Group);
        row=Array.IndexOf(Current,found[index]);
        if(page==3)perfTab=PerfSection(row);
        focus=true;searching=false;Hover(-1);Invalidate();
    }
    void DrawSearch(Graphics g){
        var found=Matches();
        Box(g,Color.FromArgb(174,9,10,17),0,0,940,H);
        Box(g,Color.FromArgb(37,36,49),198,88,606,477,14);
        LabelAt(g,query.Length>0?query+"│":changedOnly?"Custom settings":"Find a setting",221,98,315,38,19,light,true);
        LabelAt(g,found.Count+(found.Count==1?" result":" results"),577,98,147,38,14,muted,false,true);

        LabelAt(g,"Enter to go to a setting    ·    ↑ ↓ or scroll to browse",222,510,551,42,14,muted);
        int start=MatchStart(found.Count);
        if(found.Count==0)LabelAt(g,changedOnly&&query.Length==0?"All settings are at their defaults.":"No matches. Try a shorter search.",221,153,548,50,16,muted);
        for(int i=start;i<Math.Min(start+6,found.Count);i++){
            int y=146+(i-start)*59;
            var o=found[i];
            int p=Array.FindIndex(options,a=>a.Contains(o));
            if(match==i||hover==200+i)Box(g,Color.FromArgb(77,27,64),211,y,580,55,7);
            LabelAt(g,o.Name,223,y+2,326,29,16,match==i?gold:light,true);
            LabelAt(g,p<0?"Advanced Graphics / "+o.Group:pages[p],223,y+28,325,23,13,muted);
            LabelAt(g,o.Custom??DisplayValue(o,o.Index),554,y,218,54,14,light,false,true);
        }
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
    Option[] Current {get{return page==QualityPage?quality[qualityGroup]:options[page];}}
    bool Skip {get{return Get("NoPrewarm").Index==1;}}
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
    string gpuName="Graphics adapter";
    void IdentifyDisplay(){
        var d=new Display(); d.Size=Marshal.SizeOf(d);
        for(int i=0;EnumDisplayDevices(null,i,ref d,0);i++){
            if((d.Flags&4)!=0){gpuName=d.Description;break;}
        }
    }
    readonly List<string> retained=new List<string>();
    string PreferencesPath {get{return Path.Combine(here,"launcher.ini");}}
    string saveError="";
    void GraphicsProfile(int action){
        if(action<1||action>6)return;
        var slot=(action-1)%3+1;
        string folder=Path.Combine(here,"profiles");
        string path=Path.Combine(folder,"graphics-"+slot+".ini");
        var entries=options[1].Where(o=>o.Key!="PROFILE_ACTION").Concat(new[]{Get("FRAME_RATE")}).ToArray();
        try {
            if(action<=3){
                Directory.CreateDirectory(folder);
                var temp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
                File.WriteAllLines(temp,entries.Select(o=>o.Key+"="+o.Tokens[o.Index]),new UTF8Encoding(false));
                if(File.Exists(path))File.Replace(temp,path,path+".bak");else File.Move(temp,path);
            }else{
                if(!File.Exists(path)){saveError="Graphics slot "+slot+" is empty.";return;}
                var choices=new Dictionary<Option,int>();
                foreach(string line in File.ReadAllLines(path)){
                    var pair=line.Split('=');
                    var o=entries.FirstOrDefault(e=>e.Key==pair[0]);
                    if(pair.Length!=2||o==null)throw new FormatException("Unexpected profile entry.");
                    int i=Array.IndexOf(o.Tokens,pair[1]);
                    if(i<0)throw new FormatException("Invalid "+o.Name+" value.");
                    choices.Add(o,i);
                }
                if(choices.Count!=entries.Length)throw new FormatException("Incomplete profile.");
                foreach(var choice in choices)choice.Key.Index=choice.Key.Saved=choice.Value;
                SavePreferences();
                if(saveError!="")return;
            }
            saveError="";
            Get("PROFILE_ACTION").Values[0]=(action<=3?"Saved ":"Loaded ")+slot;
        }catch(Exception ex){saveError="Graphics profile failed. "+ex.Message;}
    }
    void LoadPreferences(){
        var byKey=All.Where(o=>!o.InOptions).ToDictionary(o=>o.Key,StringComparer.OrdinalIgnoreCase);
        foreach(var o in byKey.Values)o.Initial=o.Saved=o.Index;
        if(!File.Exists(PreferencesPath))return;
        try{
            foreach(string line in File.ReadAllLines(PreferencesPath)){
                var pair=line.Split('=');
                Option o;
                if(pair.Length!=2||!byKey.TryGetValue(pair[0].Trim(),out o)){retained.Add(line);continue;}
                int index=Array.FindIndex(o.Tokens,t=>t.Equals(pair[1].Trim(),StringComparison.OrdinalIgnoreCase));
                if(index>=0)o.Index=o.Saved=index;
            }
        }catch(Exception ex){saveError="Cannot read launcher.ini. "+ex.Message;}
    }
    void SavePreferences(){
        string path=PreferencesPath,temp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
        try{
            var lines=All.Where(o=>!o.InOptions && o.Saved!=o.Initial)
                .Select(o=>o.Key+"="+o.Tokens[o.Saved]).Concat(retained);
            File.WriteAllLines(temp,lines,new UTF8Encoding(false));
            if(File.Exists(path))File.Replace(temp,path,path+".bak");
            else File.Move(temp,path);
            saveError="";
        }catch(Exception ex){
            saveError="Settings not saved. "+ex.Message;
            try{File.Delete(temp);}catch(IOException){}catch(UnauthorizedAccessException){}
        }
    }
    static readonly string[] scales={"","1","0.77","0.75","0.6666666666666666","0.58","0.5","0.3333333333333333"};
    string ShaderPath {get{return Path.Combine(here,"options.ini");}}
    static readonly Regex ShaderLine=OptionLine("shader_math"), GenerationLine=OptionLine("amd_generation");
    static Regex OptionLine(string key){
        return new Regex(@"(?im)^([ \t]*"+key+@"[ \t]*=[ \t]*)([^;#\r\n]*?)(?=[ \t]*(?:[;#]|\r?$))");
    }
    static readonly string[] shaderTokens={"ask","normal","advanced"};
    bool SaveOption(Option option,int index){
        string temp=ShaderPath+"."+Guid.NewGuid().ToString("N")+".tmp";
        try{
            bool shader=option.Key=="SHADER";
            string key=shader?"shader_math":"amd_generation";
            string value=shader?shaderTokens[index]:option.Tokens[index];
            Regex line=shader?ShaderLine:GenerationLine;
            bool exists=File.Exists(ShaderPath);
            string ini=exists?File.ReadAllText(ShaderPath):"";
            if(line.Matches(ini).Count>1)throw new IOException("Multiple "+key+" entries in options.ini.");
            string nl=ini.Contains("\n")&&!ini.Contains("\r\n")?"\n":Environment.NewLine;
            string updated=line.IsMatch(ini)?line.Replace(ini,m=>m.Groups[1].Value+value):
                ini+(ini.Length==0||ini.EndsWith("\n")?"":nl)+key+" = "+value+nl;
            File.WriteAllText(temp,updated,new UTF8Encoding(false));
            if(exists)File.Replace(temp,ShaderPath,null);
            else File.Move(temp,ShaderPath);
            saveError="";return true;
        }catch(Exception ex){
            saveError=option.Name+" unchanged. "+ex.Message;
            try{File.Delete(temp);}catch(IOException){}catch(UnauthorizedAccessException){}
            return false;
        }
    }
    public ZonXForm(string folder,string[] args)
    {
        here=folder;
        LoadQuality();
        InitializeBindings();
        Icon=System.Drawing.Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        Text=Launcher.Title; StartPosition=FormStartPosition.CenterScreen;
        AutoScaleMode=AutoScaleMode.None; 
        FormBorderStyle=FormBorderStyle.None; MaximizeBox=false;
        BackColor=dark; DoubleBuffered=true; KeyPreview=true;
        IdentifyDisplay();
        FitPage();
        options[1][1]=Get("RESOLUTION"); options[2][0]=Get("CONTROLS"); options[4][4]=Get("NoPrewarm");
        Get("FRAME_RATE").Index=2;
        foreach(var pair in new Dictionary<string,string>{
            {"ANTILAG2","Off"},{"REFLEX","Off"},{"MOTION_BLUR","Off"},{"SHARPENING","0"},
            {"GRAPH_HISTORY","180"},{"GRAPH_TARGET","60"},{"GRAPH_LIMIT","20"},
            {"PANEL_SCALE","100"},{"PANEL_OPACITY","100"},{"GRAPH_SPIKE_COLOR","Pink"},
            {"GRAPH_TARGET_COLOR","White"},{"GRAPH_THICKNESS","2"},{"GRAPH_FILL","20"}
        })Get(pair.Key).Index=Array.IndexOf(Get(pair.Key).Tokens,pair.Value);
        foreach(var metric in options[3].Where(o=>o.Sample!=null && o.Key!="GRAPH_GPU" && o.Key!="GRAPH_VRAM"))metric.Index=1;
        if(File.Exists(ShaderPath)){
            string ini=File.ReadAllText(ShaderPath);
            var shader=ShaderLine.Match(ini);
            if(shader.Success)Get("SHADER").Index=Math.Max(0,Array.IndexOf(shaderTokens,shader.Groups[2].Value.ToLowerInvariant()));
            var generation=GenerationLine.Match(ini);
            if(generation.Success){
                var amd=Get("AMD_GEN");
                amd.Index=Math.Max(0,Array.IndexOf(amd.Tokens,generation.Groups[2].Value.ToLowerInvariant()));
            }
            var rate=Regex.Match(ini,@"(?im)^\s*frame_rate\s*=\s*(\d+)");
            if(rate.Success)Get("FRAME_RATE").Index=Math.Max(0,Array.IndexOf(Get("FRAME_RATE").Tokens,rate.Groups[1].Value));
        }
        ReadDisplayValues();
        LoadPreferences();
        compact=Get("PERF_OVERLAY").Index==2;
        // Shortcut flags affect this window only unless the player changes the row.
        var keep=new List<string>();
        foreach(string arg in args){
            switch(arg.ToLowerInvariant()){
                case "-seriesx":Get("SeriesS").Index=0;break;
                case "-seriess":Get("SeriesS").Index=1;break;
                case "-noprewarm":Get("NoPrewarm").Index=1;break;
                case "-intro":Get("Intro").Index=1;break;
                default:keep.Add(arg);break;
            }
        }
        passthrough=keep.ToArray();
        timer.Tick+=(s,e)=>TickLaunch();
        animation.Tick+=(s,e)=>{
            if(WindowState==FormWindowState.Minimized)return;
            if(percent<0||watch.Elapsed.TotalMilliseconds-barChangedAt<=350)
                Invalidate(new Rectangle(68*ClientSize.Width/940,353*ClientSize.Height/H,
                    805*ClientSize.Width/940+2,17*ClientSize.Height/H+2));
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
    // Each stage has its own event. The child never needs to open a file that the UI is reading.
    readonly System.Threading.EventWaitHandle[] signals=new System.Threading.EventWaitHandle[3];
    string startupError="";
    internal ProcessStartInfo Command(){
        var switches=new List<string>(passthrough);
        if(Get("SeriesS").Index==1)switches.Add("-SeriesS");
        if(Skip)switches.Add("-NoPrewarm");
        if(Get("Intro").Index==1)switches.Add("-Intro");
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
        int mode=Get("CONTROLS").Index;
        env["ZONX_UI_CONTROLS"]=new[]{"auto","mnk","pad","pad","pad"}[mode];
        env["ZONX_UI_PROMPTS"]=new[]{"auto","keys","xbox","playstation","auto"}[mode];
        env["ZONX_UI_STREAM_BUDGET"]="title";
        foreach(var o in All){
            string v=o.Tokens[o.Index].ToLowerInvariant();
            if(v=="default")continue;
            switch(o.Key){
                case "PROFILE_ACTION":case "CONTROLS":case "SHADER":case "SeriesS":case "Intro":case "NoPrewarm":continue;
                case "PROMPTS":if(o.Index==0)continue;if(o.Index==1){env.Remove("ZONX_UI_PROMPTS");continue;}break;
                case "UPSCALER_SCALE":v=scales[o.Index];break;
                case "PANEL_CORNER":v=v.Replace(' ','-');break;
                case "PERF_OVERLAY":if(o.Index==0)continue;v=new[]{"","0","mini","medium"}[o.Index];break;
                case "REFLEX_LIMIT":case "DS_TRIGGERS":case "MOUSE_INVERT_Y":case "DS_HAPTICS":v=v=="on"?"1":"0";break;
                default:if(o.IsSwitch)v=o.Index==0?"1":"0";break;
            }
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
            status="Preparing your session";detail=Get("CONTROLS").Value+"    /    "+Get("SeriesS").Value;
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
            timer.Dispose();animation.Dispose();foreach(var banner in banners)banner.Dispose();
            if(Icon!=null){var mark=Icon;Icon=null;mark.Dispose();}
            if(child!=null)child.Dispose();
            foreach(var signal in signals)if(signal!=null)signal.Dispose();
        }
        base.Dispose(disposing);
    }
}

