using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Linq;
using System.Windows.Forms;

sealed partial class ZonXForm {
    const int EditorOffset=106;
    int H { get {return page==0?592:828;} }
    void FitPage(){
        var area=IsHandleCreated?Screen.FromControl(this).WorkingArea:Screen.FromPoint(Cursor.Position).WorkingArea;
        double scale=Math.Min(1,Math.Min(area.Width/940.0,area.Height/828.0));
        ClientSize=new Size((int)(940*scale),(int)(H*scale));
        if(IsHandleCreated&&Bottom>area.Bottom)Top=Math.Max(area.Top,area.Bottom-Height);
    }
    readonly Bitmap[] banners=new[]{"play","graphics","controller","performance","advanced"}.Select(name=>LoadPad(name+".png")).ToArray();
    readonly Dictionary<int, Rectangle> areas=new Dictionary<int, Rectangle>();
    readonly Color line=Color.FromArgb(48,42,58);
    bool focus,compact;
    int perfTab;
    void Rim(Graphics g,int x,int y,int w,int h,bool lit){
        if(lit){
            for(int i=10;i>0;i-=2)
                using(var pen=new Pen(Color.FromArgb(10,coral),i))g.DrawRectangle(pen,x,y,w,h);
            Box(g,Color.FromArgb(37,18,37),x,y,w,h,4);
        }
        using(var pen=new Pen(lit?coral:Color.FromArgb(74,65,84),1))g.DrawRectangle(pen,x,y,w,h);
    }
    void Mark(Graphics g,int x,int y,int w){
        for(int i=14;i>1;i-=2)Box(g,Color.FromArgb(14,coral),x,y-i/2,w,i);
        Box(g,coral,x,y-1,w,3);Box(g,Color.FromArgb(255,199,230),x,y,w,1);
    }
    void Button(Graphics g,int id,string label,int x,int y,int w,int h,bool lit=false){
        areas[id]=new Rectangle(x,y,w,h);
        Rim(g,x,y,w,h,lit||hover==id);
        Center(g,label,areas[id],lit||hover==id?light:muted,14);
    }
    void Tab(Graphics g,int id,string name,int x,int y,int w,int h,bool current){
        areas[id]=new Rectangle(x,y,w,h);
        Center(g,name,areas[id],current?light:hover==id?coral:muted,14);
        if(current)Mark(g,x+10,y+h-2,w-20);
    }
    void Header(Graphics g){
        LabelAt(g,"ZON",25,0,85,60,28,light,true);
        LabelAt(g,"X",83,0,42,60,28,coral,true);
        int x=119;
        int[] widths={55,84,97,111,90,160};
        for(int i=0;i<pages.Length;i++){
            Tab(g,100+i,pages[i],x,0,widths[i],60,page==i);
            x+=widths[i];
        }
        areas[81]=new Rectangle(735,6,111,48);
        LabelAt(g,"Ctrl + F",735,5,66,50,12,muted,false,true);
        using(var pen=new Pen(hover==81?coral:muted,1.5f)){
            g.DrawEllipse(pen,810,22,12,12);
            g.DrawLine(pen,820,32,826,38);
        }
        areas[82]=new Rectangle(848,0,45,58);areas[83]=new Rectangle(893,0,47,58);
        Center(g,"–",areas[82],hover==82?coral:muted,18);
        Center(g,"×",areas[83],hover==83?coral:muted,21);
        g.DrawImage(banners[page==QualityPage?1:page],new Rectangle(0,60,940,124));
        Box(g,Color.FromArgb(113,44,92),0,184,940,1);
    }
    void Footer(Graphics g){
        var state=g.Save();g.TranslateTransform(0,H-828);
        Box(g,Color.FromArgb(13,11,21),0,768,940,60);
        Box(g,line,0,768,940,1);
        using(var p=new Pen(muted,1.5f)){
            g.DrawRectangle(p,33,790,23,15);
            for(int x=36;x<53;x+=10)g.DrawEllipse(p,x,794,7,7);
            g.DrawLine(p,30,788,33,788);g.DrawLine(p,33,788,33,808);
        }
        string err=saveError.Length>0?saveError:startupError;
        LabelAt(g,err.Length>0?err:gpuName,66,771,585,54,14,err.Length>0?coral:light,true,false,true);
        if(child!=null){g.Restore(state);return;}
        areas[80]=new Rectangle(673,H-50,238,40);
        Rim(g,673,778,238,40,true);
        if(hover==80)Box(g,Color.FromArgb(46,coral),674,779,236,38,3);
        using(var p=new Pen(light,1.4f))g.DrawPolygon(p,new[]{new Point(695,791),new Point(706,798),new Point(695,805)});
        LabelAt(g,"Launch game",713,778,112,40,15,light,true);
        Rim(g,823,788,74,20,false);
        Center(g,"Ctrl + Enter",new Rectangle(823,788,74,20),light,11);
        g.Restore(state);
    }
    void Group(Graphics g,string name,int first,int count,int x,int y,int w,int step=52){
        LabelAt(g,name,x-2,y,w,41,20,light,true);
        for(int i=0;i<count;i++)Setting(g,first+i,x,y+44+i*step,w,step);
    }
    static bool Slider(Option o){return o.Key.EndsWith("_DENSITY")||o.Key=="SHARPENING"||o.Key=="PANEL_SCALE"||o.Key=="PANEL_OPACITY";}
    void ColorSample(Graphics g,Option o,int index,int x,int y){
        if(!o.Key.EndsWith("_COLOR"))return;
        var color=o.Key=="PANEL_COLOR"?panelColors[index]:traceColors[index];
        Box(g,muted,x-1,y-7,14,14,7);
        Box(g,color,x,y-6,12,12,6);
    }
    void Setting(Graphics g,int i,int x,int y,int w,int h){
        var o=Current[i];
        areas[i]=new Rectangle(x,y,w,h);
        bool active=hover==i||(focus&&row==i);
        if(active)Rim(g,x-6,y+3,w+12,h-6,true);
        else Box(g,line,x,y+h-1,w,1);
        int mid=y+h/2,end=x+w;
        LabelAt(g,o.Name,x-2,y,w-146,h,15,light,true);
        if(o.IsSwitch||o.Key=="NoPrewarm"||o.Key=="Intro"){
            bool on=o.Key=="Intro"?o.Index==1:o.Index==0;
            Box(g,on?coral:muted,end-36,mid-10,36,20,10);
            Box(g,on?Color.FromArgb(72,20,51):Color.FromArgb(79,70,94),end-35,mid-9,34,18,9);
            Box(g,on?Color.FromArgb(255,166,224):light,end-(on?17:31),mid-6,12,12,6);
        }else{
            if(Slider(o)){
                int start=o.Tokens[0]=="Default"?1:0;
                int effective=o.Index;
                if(effective<start)effective=Math.Max(start,Array.IndexOf(o.Tokens,inherited[o.Key]));
                int fill=(effective-start)*86/(o.Values.Length-1-start);
                Box(g,muted,end-163,mid-2,86,4,2);
                if(fill>0)Box(g,coral,end-163,mid-2,fill,4,2);
                Box(g,coral,end-170+fill,mid-7,14,14,7);
            }
            ColorSample(g,o,o.Index,end-103,mid);
            LabelAt(g,o.Custom==null?DisplayValue(o,o.Index):"Custom · "+o.Custom,end-239,y,224,h,14,active?gold:light,true,true);
            using(var p=new Pen(muted,1.7f))g.DrawLines(p,new[]{new Point(end-10,mid-2),new Point(end-6,mid+2),new Point(end-2,mid-2)});
        }
    }
    void Advanced(Graphics g){
        LabelAt(g,"Shader math",28,207,470,40,22,light,true);
        var shader=Current[0];areas[0]=new Rectangle(29,264,882,94);
        for(int n=1;n<=2;n++){
            int x=n==1?29:479;
            bool on=shader.Index==n;
            areas[90+n]=new Rectangle(x,264,432,94);
            Rim(g,x,264,432,94,on||hover==90+n);
            LabelAt(g,shader.Values[n],x+16,273,325,32,18,on?light:muted,true);
            if(on)LabelAt(g,"✓",x+397,273,30,32,18,coral,true);
            LabelAt(g,n==1?"Standard math for consistent visuals.":"May improve AMD RDNA performance. Some scenes may show visual artifacts.",x+16,304,398,45,14,muted,false,false,true);
        }
        LabelAt(g,shader.Index==0?"Choose a mode now or decide on first launch.":"Next launch uses "+shader.Value+" and the "+(shader.Index==1?"cache":"cache-advanced")+" folder.",29,368,874,40,15,gold,true);
        LabelAt(g,"Each mode keeps its own shader cache. You can switch back here at any time.",29,403,873,30,14,muted);
        Setting(g,1,29,447,882,56);
        Group(g,"Population",2,2,29,527,416);
        Group(g,"Startup",4,2,495,527,416);
    }
    void Popup(Graphics g){
        var r=areas[row];var o=Current[row];int n=o.Values.Length;
        int shown=Math.Min(n,12),first=Math.Min(n-shown,Math.Max(0,choice-shown/2));
        int x=r.Right-285,y=Math.Max(65,Math.Min(H-68-shown*35,r.Top-(choice-first)*35));
        Box(g,Color.FromArgb(112,6,4,13),0,0,940,H);
        Box(g,Color.FromArgb(27,22,39),x-7,y-7,299,shown*35+14,6);
        Rim(g,x-7,y-7,299,shown*35+14,false);
        for(int j=0;j<shown;j++){
            int i=first+j;
            areas[300+i]=new Rectangle(x,y+j*35,285,35);
            if(choice==i||hover==300+i)Rim(g,x,y+j*35,285,34,true);
            LabelAt(g,DisplayValue(o,i),x+10,y+j*35,249,35,15,i==o.Index?gold:light,true);
            ColorSample(g,o,i,x+227,y+j*35+17);
            if(i==o.Index&&o.Custom==null)LabelAt(g,"✓",x+256,y+j*35,25,35,14,gold,true);
        }
        if(shown<n)Box(g,coral,x+288,y+first*35*shown/n,2,shown*shown*35/n);
    }
    protected override void OnPaint(PaintEventArgs e){
        var g=e.Graphics;g.Clear(dark);
        g.ScaleTransform(ClientSize.Width/940f,ClientSize.Height/(float)H);
        g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;
        g.SmoothingMode=SmoothingMode.AntiAlias;
        g.InterpolationMode=InterpolationMode.HighQualityBicubic;
        areas.Clear();Header(g);Footer(g);
        if(child!=null){
            LabelAt(g,status,68,269,690,65,27,light,true);
            LabelAt(g,percent<0?"":percent+"%",720,269,153,65,27,gold,true,true);
            DrawBar(g);LabelAt(g,detail,68,383,807,60,16,muted,false,false,true);return;
        }
        if(editing){
            var s=g.Save();g.TranslateTransform(0,EditorOffset);DrawEditor(g);g.Restore(s);return;
        }
        if(page==0){
            Group(g,"Gameplay",0,3,29,225,416,60);Group(g,"Startup",3,2,495,225,416,60);
        }else if(page==1){
            Group(g,"Display",0,4,29,199,413,39);
            Group(g,"Picture",4,3,29,402,413,39);
            Setting(g,15,29,563,413,39);Setting(g,16,29,602,413,39);
            Setting(g,18,29,648,413,44);
            Group(g,"Upscaling",7,3,498,199,413,39);
            Group(g,"Frame generation",10,2,498,363,413,39);
            Setting(g,17,498,485,413,39);
            Group(g,"Hardware",12,3,498,527,413,39);
        }else if(page==2){
            Button(g,84,"‹   Button map",29,201,138,35);
            Group(g,"Input",0,4,29,251,413);Group(g,"DualSense",4,5,498,251,413);
        }else if(page==3)Performance(g);
        else if(page==QualityPage)DrawQuality(g);
        else Advanced(g);
        int item=hover>=0&&hover<Current.Length?hover:focus?row:-1;
        if(item>=0&&page!=3&&page!=QualityPage)LabelAt(g,Current[item].Help,29,H-122,882,57,14,muted,false,false,true);
        if(open)Popup(g);
        if(searching)DrawSearch(g);
    }
    static readonly string[] perfNames={"Layout","Graph","Style","Metrics","System","Rendering"};
    static readonly string[] perfKeys={"PERF_OVERLAY","GRAPH_STYLE","GRAPH_SPIKE_COLOR","GRAPH_OUTPUT","GRAPH_CPU","GRAPH_UPSCALER"};
    int PerfStart(int tab){
        var settings=options[3];
        return tab==perfKeys.Length?settings.Length:Array.FindIndex(settings,o=>o.Key==perfKeys[tab]);
    }
    int PerfSection(int index){
        for(int i=perfKeys.Length-1;i>0;i--)if(index>=PerfStart(i))return i;
        return 0;
    }
    static readonly Color[] traceColors={
        Color.FromArgb(94,244,239),Color.FromArgb(255,70,175),Color.FromArgb(246,247,252),
        Color.FromArgb(163,243,106),Color.FromArgb(255,192,72),Color.FromArgb(108,173,255),
        Color.FromArgb(195,146,255),Color.FromArgb(255,100,103)
    };
    static readonly Color[] panelColors={
        Color.FromArgb(16,14,25),Color.FromArgb(90,46,99),Color.FromArgb(38,40,44),
        Color.FromArgb(14,24,58),Color.FromArgb(8,50,60),Color.FromArgb(16,52,30),
        Color.FromArgb(76,14,30),Color.FromArgb(52,26,96),Color.FromArgb(64,40,22),Color.FromArgb(10,12,30)
    };
    bool EnabledMetric(string key){return Get(key).Index==0;}
    void Performance(Graphics g){
        for(int i=0;i<perfNames.Length;i++)Tab(g,110+i,perfNames[i],19+i*101,190,101,50,perfTab==i);
        Button(g,118,"Reset to defaults",742,198,169,34);
        Box(g,line,29,241,882,1);
        int start=PerfStart(perfTab),count=PerfStart(perfTab+1)-start;
        string[] titles={"F9 overlay","Frame time","Graph appearance","FPS and hardware","System usage","Rendering details"};
        Group(g,titles[perfTab],start,count,29,262,416,46);
        int item=hover>=start&&hover<start+count?hover:focus?row:-1;
        string hint=item>=0?Current[item].Help:"";
        if(hint=="")hint=perfTab>=3?"Choose which readings appear in Detailed. Unavailable readings show a dash.":"Changes are saved automatically and apply on the next launch.";
        LabelAt(g,hint,29,688,415,64,14,muted,false,false,true);
        LabelAt(g,"F9 PREVIEW",488,264,163,40,12,muted,true);
        Button(g,88,"Detailed",729,268,86,32,!compact);Button(g,89,"Compact",825,268,86,32,compact);
        var bounds=new Rectangle(488,318,423,422);
        using(var hatch=new HatchBrush(HatchStyle.LightUpwardDiagonal,Color.FromArgb(38,32,51),Color.FromArgb(28,24,40)))
            g.FillRectangle(hatch,bounds);
        int corner=Get("PANEL_CORNER").Index;
        bool graph=Get("GRAPH_STYLE").Index!=2&&(!compact||EnabledMetric("GRAPH_MINI"));
        var readings=Current.Where(o=>o.Sample!=null&&o.Index==0).ToArray();
        int height=compact?(graph?111:65):91+(graph?112:0)+(EnabledMetric("GRAPH_LOWS")?58:0)+readings.Length*24;
        float scale=Math.Min(int.Parse(Get("PANEL_SCALE").Value)/100f,Math.Min(392f/height,393f/304));
        var state=g.Save();
        g.TranslateTransform((corner&1)==0?502:897-304*scale,(corner&2)==0?332:726-height*scale);
        g.ScaleTransform(scale,scale);
        Box(g,Color.FromArgb(255*int.Parse(Get("PANEL_OPACITY").Value)/100,panelColors[Get("PANEL_COLOR").Index]),0,0,304,height,7);
        Box(g,coral,6,0,292,1);
        LabelAt(g,"ZON",12,5,50,25,15,light,true);LabelAt(g,"X",44,5,21,25,15,coral,true);
        LabelAt(g,"SAMPLE DATA",157,5,131,25,11,muted,true,true);
        if(compact){
            string summary="60 FPS";
            if(EnabledMetric("GRAPH_OUTPUT"))summary+="    FG 120";
            if(EnabledMetric("PANEL_SMALL_DETAIL")){
                summary+="    16.7 ms";
                if(EnabledMetric("GRAPH_LOWS"))summary+="    1% 49";
            }
            LabelAt(g,summary,13,25,279,33,14,light,true);
        }else{
            string[] names={"BASE FPS","EST. OUTPUT","FRAME TIME"};
            for(int i=0;i<3;i++){
                if(i==1&&!EnabledMetric("GRAPH_OUTPUT"))continue;
                int x=13+i*97;
                LabelAt(g,names[i],x,32,95,20,11,muted,true);
                LabelAt(g,new[]{"60","120","16.7 ms"}[i],x,50,93,30,20,light,true);
            }
        }
        int y=compact?62:86;
        if(graph){PreviewGraph(g,y);y+=112;}
        if(!compact){
            if(EnabledMetric("GRAPH_LOWS")){
                for(int j=0;j<3;j++){
                    LabelAt(g,new[]{"1% LOW","0.1% LOW","PEAK · 60 S"}[j],13+97*j,y,94,23,11,muted,true);
                    LabelAt(g,new[]{"49 FPS","38 FPS","35.6 ms"}[j],13+97*j,y+22,94,20,14,light,true);
                }
                y+=58;
            }
            foreach(var o in readings){
                LabelAt(g,o.Name,13,y,144,22,12,muted);
                string sample=o.Sample;
                if(o.Key=="GRAPH_HITCHES")sample=PreviewTimes().Count(ms=>ms>SpikeLimit())+" / "+Get("GRAPH_HISTORY").Value+" frames";
                LabelAt(g,sample,151,y,139,22,12,light,true,true);
                y+=24;
            }
        }
        g.Restore(state);
    }
    double SpikeLimit(){
        return EnabledMetric("GRAPH_SPIKES")?double.Parse(Get("GRAPH_LIMIT").Value,System.Globalization.CultureInfo.InvariantCulture):double.PositiveInfinity;
    }
    double[] PreviewTimes(){
        var rng=new Random(87);
        int frames=compact?90:int.Parse(Get("GRAPH_HISTORY").Value);
        return Enumerable.Range(0,frames).Select(j=>j%73==43?34.2:j%34==11?23:15+rng.NextDouble()*3).ToArray();
    }
    void PreviewGraph(Graphics g,int y){
        int h=compact?38:81,target=int.Parse(Get("GRAPH_TARGET").Value);
        var times=PreviewTimes();
        double limit=SpikeLimit(),top=Math.Max(1000.0/30,times.Max());
        Color trace=traceColors[Get("GRAPH_COLOR").Index],spike=traceColors[Get("GRAPH_SPIKE_COLOR").Index];
        int fill=compact?0:int.Parse(Get("GRAPH_FILL").Value);
        float thickness=int.Parse(Get("GRAPH_THICKNESS").Value)*0.75f;
        if(!compact&&EnabledMetric("GRAPH_GRID")){
            for(int j=0;j<=4;j++)Box(g,Color.FromArgb(25,light),15+68*j,y,1,h);
            for(int j=0;j<=2;j++)Box(g,Color.FromArgb(32,light),15,y+j*h/2,272,1);
        }
        if(!compact&&target>0)for(int j=0;j<270;j+=7)
            Box(g,traceColors[Get("GRAPH_TARGET_COLOR").Index],15+j,y+h-(int)(1000*h/target/top),3,1);
        float lastX=15,lastY=y+h-(float)(times[0]*h/top);
        for(int j=0;j<times.Length;j++){
            float px=15+j*272f/(times.Length-1),py=y+h-(float)(times[j]*h/top);
            Color ink=times[j]>limit?spike:trace;
            if(EnabledMetric("GRAPH_STYLE")){
                if(fill>0)using(var brush=new LinearGradientBrush(new PointF(px,py),new PointF(px,y+h),Color.FromArgb(255*fill/100,ink),Color.FromArgb(0,ink)))
                    g.FillRectangle(brush,lastX,py,px-lastX,y+h-py);
                using(var pen=new Pen(ink,thickness))g.DrawLine(pen,lastX,lastY,px,py);
            }else using(var pen=new Pen(ink,Math.Max(1f,272f/times.Length-0.65f)))g.DrawLine(pen,px,py,px,y+h);
            lastX=px; lastY=py;
        }
        if(compact)return;
        if(EnabledMetric("GRAPH_PEAK")){
            int x=15+Array.IndexOf(times,times.Max())*272/(times.Length-1);
            Box(g,times.Max()>limit?spike:trace,x-2,y-2,5,5);
            LabelAt(g,"34.2 ms",x+5,y-12,65,16,10,light,true);
        }
        LabelAt(g,times.Length+" frames",13,y+h,124,24,11,muted);
        if(target>0)LabelAt(g,target+" FPS target",157,y+h,132,24,11,muted,false,true);
    }
    void Hover(int id){
        if(hover!=id){hover=id;Cursor=id<0?Cursors.Default:Cursors.Hand;Invalidate();}
    }
    void SelectPage(int n,bool map=true){
        if(editing&&dirty){editNote="Save or discard your binding changes first.";Invalidate();return;}
        editing=false;open=false;focus=false;page=n;row=0;perfTab=0;FitPage();
        if(page==2&&map)OpenBindings();
        Hover(-1);Invalidate();
    }
    void SelectOption(int index){
        var o=Current[row];open=false;
        if(o.Key=="PROFILE_ACTION"){GraphicsProfile(index);Hover(-1);Invalidate();return;}
        if(o.Key=="REFLEX_LIMIT"&&index==1&&Get("REFLEX").Index<2)Get("REFLEX").Index=Get("REFLEX").Saved=2;
        if(o.Key=="REFLEX"&&index<2)Get("REFLEX_LIMIT").Index=Get("REFLEX_LIMIT").Saved=0;
        if(page==QualityPage){SaveQuality(o,index);Hover(-1);Invalidate();return;}
        if(o.InOptions&&!SaveOption(o,index)){Invalidate();return;}
        o.Saved=o.Index=index;
        if(o.Key=="PERF_OVERLAY"&&index>=2)compact=index==2;
        if(o.Key=="GRAPH_MINI"||o.Key=="PANEL_SMALL_DETAIL")compact=true;
        if(page==3&&perfTab>=3&&o.Key!="GRAPH_OUTPUT"&&o.Key!="GRAPH_LOWS")compact=false;
        if(!o.InOptions)SavePreferences();
        Hover(-1);Invalidate();
    }
    void Change(int step){
        var o=Current[row];
        SelectOption((o.Index+o.Values.Length+step)%o.Values.Length);
    }
    void ResetOverlay(){
        foreach(var setting in options[3])setting.Saved=setting.Index=setting.Initial;
        compact=false;SavePreferences();Invalidate();
    }
    void ActivateRow(){
        var o=Current[row];
        if(o.IsSwitch||o.Key=="NoPrewarm"||o.Key=="Intro")Change(1);
        else {choice=o.Index;open=true;Invalidate();}
    }
    void PerfTab(int i){perfTab=i;row=PerfStart(i);focus=false;Hover(-1);Invalidate();}
    int Target(int x,int y){
        if(searching){
            int start=MatchStart(Matches().Count);
            return x>=211&&x<=791&&y>=146&&y<500?200+start+(y-146)/59:-1;
        }
        if(editing&&y>=184&&y<768)return EditorTarget(x,y-EditorOffset);
        foreach(var pair in areas){
            int id=pair.Key;
            if(open!=(id>=300)||child!=null&&id!=82||page==4&&id==0)continue;
            if(pair.Value.Contains(x,y))return id;
        }
        return -1;
    }
    protected override void OnMouseMove(MouseEventArgs e){
        Hover(Target(e.X*940/ClientSize.Width,e.Y*H/ClientSize.Height));
    }
    protected override void OnMouseLeave(EventArgs e){Hover(-1);}
    protected override void OnDeactivate(EventArgs e){searching=false;open=false;recording=false;Invalidate();base.OnDeactivate(e);}
    protected override void OnMouseWheel(MouseEventArgs e){
        int delta=e.Delta>0?-1:1;
        if(open)choice=Math.Max(0,Math.Min(choice+delta,Current[row].Values.Length-1));
        if(searching)match=Math.Max(0,Math.Min(match+delta,Matches().Count-1));
        Hover(-1);Invalidate();
    }
    bool CanLeave(){
        if(!editing||!dirty)return true;
        editNote="Save or discard your binding changes first.";Invalidate();return false;
    }
    protected override void OnMouseDown(MouseEventArgs e){
        int x=e.X*940/ClientSize.Width,y=e.Y*H/ClientSize.Height;
        if(editing&&(recording||y>=184&&y<768)){EditorClick(e,x,y-EditorOffset);return;}
        if(e.Button!=MouseButtons.Left)return;
        int id=Target(x,y);
        if(searching){if(id>=200)PickMatch(id-200);else searching=false;Invalidate();return;}
        if(open){if(id>=300)SelectOption(id-300);else open=false;Invalidate();return;}
        if(id==82){WindowState=FormWindowState.Minimized;return;}
        if(id<0&&y<60){ReleaseCapture();SendMessage(Handle,0xA1,(IntPtr)2,IntPtr.Zero);return;}
        if(child!=null||id<0||!CanLeave())return;
        if(id==83){Close();return;}
        if(id==80){BeginLaunch();return;}
        if(id==81){editing=false;FindSetting();return;}
        if(id>=120){QualityGroup(id-120);return;}
        if(id==119){ResetQuality();return;}
        if(id==118){
            if(MessageBox.Show(this,"Reset all F9 overlay settings to their defaults?","Reset F9",MessageBoxButtons.YesNo,
                MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)==DialogResult.Yes){
                ResetOverlay();
            }
            return;
        }
        if(id>=110){PerfTab(id-110);return;}
        if(id>=100){SelectPage(id-100);return;}
        if(id==84){OpenBindings();return;}
        if(id>=91){row=0;SelectOption(id-90);return;}
        if(id>=88){compact=id==89;Invalidate();return;}
        row=id;focus=false;
        var o=Current[row];
        int pos=x-areas[id].Right+163;
        if(Slider(o)&&pos>=-4&&pos<=90){
            int start=o.Tokens[0]=="Default"?1:0;
            SelectOption(start+(int)Math.Round(Math.Min(86,Math.Max(0,pos))*(o.Values.Length-1-start)/86.0));return;
        }
        ActivateRow();
    }
    protected override bool ProcessCmdKey(ref Message m,Keys key){
        if(child!=null)return true;
        if(editing){
            if(recording){CaptureTrigger((int)(key&Keys.KeyCode));return true;}
            if(key==Keys.Escape||key==Keys.Enter){if(CanLeave()){editing=false;Invalidate();}return true;}
            if(key==(Keys.Alt|Keys.F4))return base.ProcessCmdKey(ref m,key);
            if(!CanLeave())return true;
            if(key==(Keys.Control|Keys.F)||key==(Keys.Control|Keys.M))editing=false;
            else if(key!=Keys.Tab&&key!=(Keys.Shift|Keys.Tab)&&key!=(Keys.Control|Keys.Enter))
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
            Hover(-1);
            int count=Current[row].Values.Length;
            if(key==Keys.Down||key==Keys.Up)choice=(choice+count+(key==Keys.Down?1:-1))%count;
            if(key==Keys.Enter||key==Keys.Space)SelectOption(choice);
            if(key==Keys.Escape||key==Keys.Tab)open=false;
            Invalidate();return true;
        }
        Hover(-1);
        switch(key){
            case Keys.Tab:case Keys.Shift|Keys.Tab:SelectPage((page+(key==Keys.Tab?1:pages.Length-1))%pages.Length);break;
            case Keys.PageDown:case Keys.PageUp:
                if(page==QualityPage)QualityGroup((qualityGroup+quality.Length+(key==Keys.PageDown?1:-1))%quality.Length);
                else if(page==3)PerfTab((perfTab+perfNames.Length+(key==Keys.PageDown?1:-1))%perfNames.Length);
                break;
            case Keys.Down:case Keys.Up:
                row=(row+Current.Length+(key==Keys.Down?1:-1))%Current.Length;focus=true;
                if(page==3)perfTab=PerfSection(row);break;
            case Keys.Left:Change(-1);break;
            case Keys.Right:Change(1);break;
            case Keys.Space:case Keys.Enter:ActivateRow();break;
            case Keys.Back:SelectOption(Current[row].Initial);break;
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
}
