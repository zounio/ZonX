using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Text;
using System.Windows.Forms;

// A saved mapping replaces just its trigger during gameplay. The existing controls.ini stays intact.
sealed partial class ZonXForm
{
    sealed class Shortcut
    {
        public int Vk,Duration,Profile;
        public bool Native;
        public HashSet<string> Outputs=new HashSet<string>();
        public string Line(){
            return (Native?"# native ":"")+Prefix[Profile]+".0x"+Vk.ToString("X2")+"="+Duration+":"+string.Join("+",Targets.Where(Outputs.Contains));
        }
    }
    static readonly string[] Targets={
        "A","B","X","Y","LB","RB","LT","RT","LS","RS","VIEW","MENU",
        "UP","DOWN","LEFT","RIGHT","LS_UP","LS_DOWN","LS_LEFT","LS_RIGHT",
        "RS_UP","RS_DOWN","RS_LEFT","RS_RIGHT"
    };
    static readonly string[] Captions={
        "A   /   Cross","B   /   Circle","X   /   Square","Y   /   Triangle",
        "LB   /   L1","RB   /   R1","LT   /   L2","RT   /   R2",
        "LS   /   L3","RS   /   R3","View / Create","Menu / Options",
        "D-pad ↑","D-pad ↓","D-pad ←","D-pad →",
        "L stick ↑","L stick ↓","L stick ←","L stick →",
        "R stick ↑","R stick ↓","R stick ←","R stick →"
    };
    static readonly int[] Durations={0,90,500,1000,2000,3000};
    static readonly string[] Modes={"While held","Tap","0.5 s","1 s","2 s","3 s"};
    readonly List<Shortcut> maps=new List<Shortcut>();
    readonly List<string> comments=new List<string>();
    string BindPath {get{return Path.Combine(here,"controller-bindings.ini");}}
    string loadedText,editNote="";
    bool editing,recording,dirty,readOnly;
    static readonly string[] Profiles={"On foot","Vehicle","Boat","Aircraft","Passenger"};
    static readonly string[] Prefix={"foot","vehicle","boat","aircraft","passenger"};
    int selected=-1,profile,duration;
    bool combo,ps;
    readonly HashSet<string> picked=new HashSet<string>();
    Shortcut Active {get{return selected<0?null:maps[selected];}}
    static string KeyName(int vk){
        switch(vk){
            case 1:return "Left mouse";
            case 2:return "Right mouse";
            case 4:return "Middle mouse";
            case 5:return "Mouse 4";
            case 6:return "Mouse 5";
            case 9:return "Tab";
            case 16:return "Shift";
            case 17:return "Ctrl";
            case 18:return "Alt";
            case 32:return "Space";
        }
        if(vk>=48&&vk<=57)return ((char)vk).ToString();
        return ((Keys)vk).ToString();
    }
    readonly HashSet<string> disabled=new HashSet<string>();
    static string Preset(){
        using(var reader=new StreamReader(typeof(ZonXForm).Assembly.GetManifestResourceStream("pc-defaults.ini")))
            return reader.ReadToEnd();
    }
    void InitializeBindings(){
        if(File.Exists(BindPath))return;
        try{
            using(var file=new FileStream(BindPath,FileMode.CreateNew,FileAccess.Write))
            using(var writer=new StreamWriter(file,new UTF8Encoding(false)))writer.Write(Preset());
        }catch(IOException){}catch(UnauthorizedAccessException){}
    }
    string InputId(int context,int vk){return Prefix[context]+".0x"+vk.ToString("X2");}
    void ReadMaps(string data){
        foreach(string raw in data.Split('\n')){
                var text=raw.Trim();
                bool native=text.StartsWith("# native ");
                if(native)text=text.Substring(9);
                if(text.Length==0)continue;
                if(text.StartsWith("#")||text.StartsWith(";")){comments.Add(text);continue;}
                int dot=text.IndexOf('.');
                int context=dot<0?0:Array.IndexOf(Prefix,text.Substring(0,dot));
                if(context<0)throw new FormatException();
                var parts=text.Substring(dot+1).Split('=',':');
                if(parts.Length!=3||!parts[0].StartsWith("0x"))throw new FormatException();
                var m=new Shortcut{Native=native,Profile=context,Vk=Convert.ToInt32(parts[0],16),Duration=int.Parse(parts[1])};
                string id=InputId(context,m.Vk);
                if(m.Vk<1||m.Vk>254||!Durations.Contains(m.Duration)||maps.Any(x=>x.Profile==context&&x.Vk==m.Vk)||disabled.Contains(id))throw new FormatException();
                if(parts[2]=="NONE"&&m.Duration==0){disabled.Add(id);continue;}
                foreach(string target in parts[2].Split('+')){
                    if(!Targets.Contains(target))throw new FormatException();
                    m.Outputs.Add(target);
                }
                maps.Add(m);
        }
    }
    void OpenBindings(){
        open=false;editing=true;recording=false;dirty=false;readOnly=false;
        maps.Clear();comments.Clear();editNote="";profile=0;combo=false;ps=Get("CONTROLS").Index==3;picked.Clear();Choose(-1);
        try{
            loadedText=File.Exists(BindPath)?File.ReadAllText(BindPath):"";
            disabled.Clear();
            if(!File.Exists(BindPath))throw new IOException();
            ReadMaps(loadedText);
        }catch(Exception){
            readOnly=true;editNote="Could not read controller-bindings.ini. The original file is untouched.";
        }
        Hover(-1);Invalidate();
    }
    // Parse the entire file before accepting an edit. SaveBindings remains
    // the only writer of the active file and preserves its rollback copy.
    void PreviewBindings(string data){
        if(data.Length>262144)throw new FormatException("Binding file too large.");
        var previous=maps.ToArray();
        var notes=comments.ToArray();
        var blocked=disabled.ToArray();
        maps.Clear();comments.Clear();disabled.Clear();
        try{
            ReadMaps(data);
            if(maps.Count==0&&disabled.Count==0)throw new FormatException("No valid bindings.");
        }catch{
            maps.Clear();maps.AddRange(previous);
            comments.Clear();comments.AddRange(notes);
            disabled.Clear();disabled.UnionWith(blocked);
            throw;
        }
        picked.Clear();combo=false;Choose(-1);dirty=true;
        editNote="Bindings imported. Save to apply, or discard to keep your old layout.";
    }
    void ShareBindings(bool import){
        try{
            if(import){
                using(var dialog=new OpenFileDialog{Title="Import controller bindings",Filter="Controller bindings (*.ini)|*.ini"}){
                    if(dialog.ShowDialog(this)!=DialogResult.OK)return;
                    if(new FileInfo(dialog.FileName).Length>262144)throw new FormatException("Binding file too large.");
                    PreviewBindings(File.ReadAllText(dialog.FileName));
                }
            }else{
                using(var dialog=new SaveFileDialog{Title="Export controller bindings",Filter="Controller bindings (*.ini)|*.ini",FileName="ZonX-controller.ini"}){
                    if(dialog.ShowDialog(this)!=DialogResult.OK)return;
                    if(string.Equals(Path.GetFullPath(dialog.FileName),Path.GetFullPath(BindPath),StringComparison.OrdinalIgnoreCase))
                        throw new IOException("Choose a separate file for the export.");
                    File.WriteAllLines(dialog.FileName,BindingLines(),new UTF8Encoding(false));
                    editNote="Controller bindings exported.";
                }
            }
        }catch(Exception ex){editNote="Could not transfer bindings. "+ex.Message;}
        Invalidate();
    }
    IEnumerable<string> BindingLines(){
        return comments.Concat(maps.Select(m=>m.Line())).Concat(disabled.Select(id=>id+"=0:NONE"));
    }
    void SaveBindings(){
        if(readOnly)return;
        if(dirty){
            string temp=BindPath+"."+Guid.NewGuid().ToString("N")+".tmp";
            try{
                if((File.Exists(BindPath)?File.ReadAllText(BindPath):"")!=loadedText){
                    editNote="Bindings changed on disk. Close and reopen the editor to reload.";Invalidate();return;
                }
                if(comments.Count==0)comments.Add("# ZonX gameplay overrides. context.virtual key = hold milliseconds : controller buttons");
                File.WriteAllLines(temp,BindingLines(),new UTF8Encoding(false));
                if(File.Exists(BindPath))File.Replace(temp,BindPath,BindPath+".bak");
                else File.Move(temp,BindPath);
            }catch(Exception ex){
                editNote="Save failed. "+ex.Message;Invalidate();return;
            }finally{
                try{if(File.Exists(temp))File.Delete(temp);}catch(IOException){}
            }
        }
        editing=false;dirty=false;Hover(-1);Invalidate();
    }
    void CaptureTrigger(int vk){
        if(vk==27){recording=false;editNote="";Invalidate();return;}
        if(vk<=0||vk>=255||(vk>=0x74&&vk<=0x79)||vk==91||vk==92){
            editNote="That key is reserved. Press a different key or mouse button.";Invalidate();return;
        }
        int other=maps.FindIndex(m=>m.Profile==profile&&m.Vk==vk);
        if(other>=0&&other!=selected){
            editNote=KeyName(vk)+" is already mapped. Press Esc and use Next saved to edit it.";Invalidate();return;
        }
        if(selected<0){maps.Add(new Shortcut{Profile=profile,Duration=duration,Outputs=new HashSet<string>(picked)});selected=maps.Count-1;}
        if(Active.Vk!=vk){
            if(Active.Vk!=0)disabled.Add(InputId(profile,Active.Vk));
            disabled.Remove(InputId(profile,vk));
            Active.Native=false;
        }
        Active.Vk=vk;recording=false;dirty=true;
        editNote="";Hover(-1);Invalidate();
    }
    // The diagram and the two legends share the same target IDs.
    readonly List<KeyValuePair<Rectangle,int>> hits=new List<KeyValuePair<Rectangle,int>>();
    void Hit(int id,int x,int y,int w,int h){
        hits.Add(new KeyValuePair<Rectangle,int>(new Rectangle(x,y,w,h),id));
    }
    int EditorTarget(int x,int y){
        if(!recording)foreach(var h in hits)
            if(h.Key.Contains(x,y)&&(!readOnly||h.Value==401))return h.Value;
        return -1;
    }
    int FindBehavior(int milliseconds){
        return maps.FindIndex(m=>m.Profile==profile&&m.Duration==milliseconds&&m.Outputs.SetEquals(picked));
    }
    void Choose(int i){
        selected=i;
        duration=i<0?0:Active.Duration;
        if(i>=0){picked.Clear();picked.UnionWith(Active.Outputs);combo=picked.Count>1;}
    }
    void EditorClick(MouseEventArgs e,int x,int y){
        if(recording){
            int vk=e.Button==MouseButtons.Left?1:e.Button==MouseButtons.Right?2:
                e.Button==MouseButtons.Middle?4:e.Button==MouseButtons.XButton1?5:e.Button==MouseButtons.XButton2?6:0;
            CaptureTrigger(vk);return;
        }
        if(e.Button!=MouseButtons.Left)return;
        int id=EditorTarget(x,y);
        if(id==401){editing=false;dirty=false;Hover(-1);Invalidate();return;}
        if(readOnly||id<0)return;
        editNote="";
        if(id==402){SaveBindings();return;}
        if(id==408||id==409){ShareBindings(id==408);return;}
        if(id==407){
            maps.Clear();comments.Clear();disabled.Clear();ReadMaps(Preset());
            picked.Clear();combo=false;Choose(-1);dirty=true;
            editNote="Default bindings loaded for all five layouts. Save to apply or discard to keep your bindings.";
        }
        else if(id>=500&&id<505){profile=id-500;picked.Clear();combo=false;Choose(-1);}
        else if(id==510||id==511)ps=id==511;
        else if(id==403&&picked.Count>0)recording=true;
        else if(id==404){
            combo=!combo;
            if(!combo&&picked.Count>1){picked.Clear();Choose(-1);}
        }else if(id==405){
            int next=maps.FindIndex(selected+1,m=>m.Profile==profile);
            Choose(next<0?maps.FindIndex(m=>m.Profile==profile):next);
        }else if(id==406&&Active!=null){
            disabled.Add(InputId(profile,Active.Vk));
            maps.RemoveAt(selected);selected=-1;dirty=true;
        }else if(id>=420&&id<426){
            duration=Durations[id-420];
            selected=FindBehavior(duration);
        }else if(id>=450&&id<474){
            int i=id-450;
            if(!combo)picked.Clear();
            if(!picked.Remove(Targets[i])){
                if(i>=12)picked.Remove(Targets[i^1]);
                picked.Add(Targets[i]);
            }
            int match=FindBehavior(duration);
            if(match<0)match=maps.FindIndex(m=>m.Profile==profile&&m.Outputs.SetEquals(picked));
            bool adding=combo;
            if(match>=0)Choose(match);else selected=-1;
            combo=adding;
        }
        Hover(-1);Invalidate();
    }
    void Center(Graphics g,string text,Rectangle rect,Color ink,int size){
        using(var font=new Font("Segoe UI",size,FontStyle.Bold,GraphicsUnit.Pixel))
        using(var brush=new SolidBrush(ink))
        using(var format=new StringFormat{Alignment=StringAlignment.Center,LineAlignment=StringAlignment.Center})
            g.DrawString(text,font,brush,rect,format);
    }
    void EditorButton(Graphics g,int id,string text,int x,int y,int w,int h,bool active=false){
        if(editing)Hit(id,x,y,w,h);
        if(active||hover==id)Rim(g,x,y,w,h,true);
        else if(id<500)Rim(g,x,y,w,h,false);
        Center(g,text,new Rectangle(x,y,w,h),active?light:muted,14);
    }
    string Caption(int i){
        if(i>=12)return Captions[i];
        return Captions[i].Split('/')[ps?1:0].Trim();
    }
    // Embedded manufacturer front views. Coordinates below are in the 940 x 664 layout.
    static Bitmap LoadPad(string name){
        using(var stream=typeof(ZonXForm).Assembly.GetManifestResourceStream(name))
        using(var source=Image.FromStream(stream))return new Bitmap(source);
    }
    static class Artwork{
        internal static readonly Bitmap Xbox=LoadPad("xbox.png"),DualSense=LoadPad("dualsense.png");
    }
    void Spot(Graphics g,int i,int x,int y,int r,bool arrow=false){
        Hit(450+i,x-r,y-r,2*r,2*r);
        bool on=picked.Contains(Targets[i]),hot=hover==450+i;
        if(on||hot||arrow){
            using(var b=new SolidBrush(arrow?(on?coral:Color.FromArgb(195,18,18,28)):Color.FromArgb(on?85:42,coral)))
                g.FillEllipse(b,x-r,y-r,2*r,2*r);
            using(var p=new Pen(on||hot?coral:Color.FromArgb(130,light),on||hot?3:1))
                g.DrawEllipse(p,x-r,y-r,2*r,2*r);
            if(arrow)Center(g,"↑↓←→"[i%4].ToString(),new Rectangle(x-r,y-r,2*r,2*r),on?dark:light,13);
        }
    }
    void Stick(Graphics g,int x,int y,int click){
        Spot(g,click,x,y,20);
        for(int j=0;j<4;j++)Spot(g,16+(click-8)*4+j,x+(j==2?-32:j==3?32:0),y+(j==0?-32:j==1?32:0),11,true);
    }
    // Default control scheme only. Omit actions that depend on the type of vehicle.
    static readonly string[][] Hints={
        new[]{"Jump / climb","Crouch","Melee","Interact","Wheel","Cover","Aim","Fire","Run","Look back","Map","Pause","Phone","HUD","Radio","Partner"},
        new[]{"Handbrake","Headlights","Door / kick","Exit","","","Brake","Accelerate","Horn","Look back","Map","Pause","Interact","Vehicle info","Radio",""},
        new[]{"","","","Exit","","","Reverse","Accelerate","","Look back","Map","Pause","","","",""},
        new[]{"","Yaw right","Yaw left","Exit","","","Throttle −","Throttle +","Gear","Look back","Map","Pause","Phone","","Radio",""},
        new[]{"","","","Exit","","","","","","Look back","Map","Pause","","","",""}
    };
    void Diagram(Graphics g){
        var state=g.Save();
        g.SetClip(new Rectangle(200,134,540,313));
        g.InterpolationMode=System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;
        if(ps)g.DrawImage(Artwork.DualSense,new Rectangle(110,92,720,406));
        else g.DrawImage(Artwork.Xbox,new Rectangle(200,22,540,540));
        g.Restore(state);
        for(int side=0;side<2;side++){
            int sign=side==0?-1:1;
            int edge=470+sign*185, shoulder=470+sign*(ps?134:91);
            for(int j=0;j<2;j++){
                int i=6+side-2*j,y=151+j*31;
                using(var p=new Pen(picked.Contains(Targets[i])||hover==450+i?coral:muted,1.5f))
                    g.DrawLine(p,edge-sign*23,y,shoulder,ps?147+j*9:148+j*10);
                EditorButton(g,450+i,Caption(i),edge-24,y-13,48,26,picked.Contains(Targets[i]));
                Hit(450+i,shoulder-26,(ps?141:142)+j*10,52,10);
            }
            Spot(g,10+side,470+sign*(ps?101:31),ps?184:226,12);
        }
        // Create and the standard touchpad click both produce View.
        if(ps){
            Hit(460,389,162,162,75);
            if(hover==460||picked.Contains("VIEW")){
                using(var pen=new Pen(coral,3))g.DrawPolygon(pen,new[]{new Point(380,155),new Point(560,155),new Point(544,246),new Point(396,246)});
            }
        }
        Stick(g,ps?400:362,ps?291:226,8);
        Stick(g,ps?540:525,ps?291:290,9);
        int dx=ps?335:415,dy=ps?232:295,d=ps?24:20;
        for(int j=0;j<4;j++)Spot(g,12+j,dx+(j==2?-d:j==3?d:0),dy+(j==0?-d:j==1?d:0),12);
        int fx=ps?605:578,fy=ps?232:227,f=ps?32:28;
        for(int i=0;i<4;i++)Spot(g,i,fx+(i==1?f:i==2?-f:0),fy+(i==0?f:i==3?-f:0),14);
        int[] order={6,4,10,8,12,13,14,15,7,5,11,9,3,2,1,0};
        for(int j=0;j<16;j++){
            int i=order[j],x=j<8?23:746,y=151+j%8*36;
            Hit(450+i,x,y,171,34);
            bool on=picked.Contains(Targets[i]);
            if(on||hover==450+i)Rim(g,x,y,171,34,true);
            var bindings=maps.Where(m=>m.Profile==profile&&m.Outputs.Count==1&&m.Outputs.Contains(Targets[i])).ToArray();
            LabelAt(g,Caption(i),x+4,y,77,19,13,on?coral:gold,true);
            LabelAt(g,Hints[profile][i],x+4,y+16,164,18,12,light);
            LabelAt(g,bindings.Length==0?"—":string.Join(" / ",bindings.Select(m=>KeyName(m.Vk))),x+78,y,88,34,12,bindings.Length==0?muted:gold,false,true);
        }
    }
    void DrawEditor(Graphics g){
        hits.Clear();
        EditorButton(g,407,"Restore defaults",219,605,190,46);
        for(int i=0;i<5;i++)EditorButton(g,500+i,Profiles[i],23+i*120,93,115,36,i==profile);
        EditorButton(g,510,"Xbox",679,93,98,36,!ps);
        EditorButton(g,511,"PlayStation",782,93,135,36,ps);
        Diagram(g);
        Box(g,Color.FromArgb(15,16,24),0,448,940,144);
        var names=Enumerable.Range(0,Targets.Length).Where(i=>picked.Contains(Targets[i])).Select(Caption);
        LabelAt(g,picked.Count==0?"Select a controller button":string.Join(" + ",names),23,457,320,44,17,light,true);
        EditorButton(g,404,combo?"✓  Combination":"Combination",350,460,144,38,combo);
        int count=maps.Count(m=>m.Profile==profile);
        if(count>0)EditorButton(g,405,"Next saved  ("+count+")",502,460,147,38);
        if(picked.Count>0)EditorButton(g,403,recording?"Press a key or mouse button":Active==null?"Assign key or mouse":KeyName(Active.Vk)+"    ·    Change",657,460,260,38,true);
        LabelAt(g,"Press behavior",23,508,160,38,15,muted,true);
        for(int i=0;i<6;i++){
            int left=180+i*104;
            EditorButton(g,420+i,Modes[i],left,508,99,38,duration==Durations[i]);
            if(FindBehavior(Durations[i])>=0)Box(g,coral,left+37,540,25,3,1);
        }
        if(Active!=null)EditorButton(g,406,"Remove",810,508,107,38);
        string note=recording?"Esc cancels capture. F5–F10 are reserved.":Active!=null?"Underlined behaviors have bindings. Choose another behavior to assign it a separate key or mouse button.":combo?"Click buttons to add or remove them from the combination. Assign one input to press them together.":
            "Select a button or stick direction, choose how long to press it, then assign a key or mouse button.";
        LabelAt(g,editNote.Length>0?editNote:note,23,547,896,43,14,editNote.Length>0?gold:muted,false,false,true);
        EditorButton(g,401,dirty?"Discard changes":"Input & feedback",23,605,184,46);
        if(!readOnly){
            EditorButton(g,408,"Import",421,605,132,46);
            EditorButton(g,409,"Export",563,605,132,46);
        }
        if(!readOnly)EditorButton(g,402,"Save bindings",708,605,205,46,true);
    }
}
