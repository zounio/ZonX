using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows.Forms;

sealed partial class ZonXForm {
    // These are the game's own settings, shared with F10. They never enter launcher.ini.
    const int QualityPage=5;
    Option[][] quality;
    string[] qualityNames;
    int qualityGroup;
    string QualityPath {get{return Path.Combine(here,"data","7952987A","settings.ini");}}
    string QualitySource {get{return File.Exists(QualityPath)?QualityPath:Path.Combine(here,"bin","settings.recommended.ini");}}
    static readonly Regex IniEntry=new Regex(@"^([ \t]*)(\w+)([ \t]*=[ \t]*)([^;#\r\n]*?)([ \t]*(?:[;#].*)?)$");

    void LoadQuality(){
        var list=new List<Option>();
        using(var reader=new StreamReader(typeof(ZonXForm).Assembly.GetManifestResourceStream("quality.tsv"))){
            string line;
            while((line=reader.ReadLine())!=null){
                var fields=line.Split('\t');
                var o=new Option(fields[3],fields[2],fields[4],fields[5]);
                o.Group=fields[0];o.Section=fields[1];o.Alias=fields[6];
                for(int i=0;i<o.Values.Length;i++){
                    string v=o.Tokens[i];
                    o.Values[i]=i==0?"Default":char.ToUpperInvariant(v[0])+v.Substring(1);
                }
                list.Add(o);
            }
        }
        qualityNames=list.Select(o=>o.Group).Distinct().ToArray();
        quality=qualityNames.Select(name=>list.Where(o=>o.Group==name).ToArray()).ToArray();
        try{
            var path=QualitySource;
            if(File.Exists(path))ReadQuality(File.ReadAllText(path));
        }catch(IOException ex){saveError=ex.Message;}catch(UnauthorizedAccessException ex){saveError=ex.Message;}
    }
    void ReadQuality(string text){
        var values=new Dictionary<string,string>(StringComparer.OrdinalIgnoreCase);
        var keys=new Dictionary<string,string>(StringComparer.OrdinalIgnoreCase);
        foreach(var o in quality.SelectMany(a=>a)){
            keys[o.Key]=o.Key;
            if(o.Alias.Length>0)keys[o.Alias]=o.Key;
        }
        foreach(string line in Regex.Split(text.TrimStart('\uFEFF'),@"\r?\n")){
            var m=IniEntry.Match(line);
            string key;
            if(m.Success&&keys.TryGetValue(m.Groups[2].Value,out key))values[key]=m.Groups[4].Value.Trim();
        }
        foreach(var o in quality.SelectMany(a=>a)){
            string value;
            if(!values.TryGetValue(o.Key,out value)||value=="")value="default";
            int i=Array.FindIndex(o.Tokens,t=>t.Equals(value,StringComparison.OrdinalIgnoreCase));
            o.Custom=i<0?value:null;
            o.Index=o.Saved=Math.Max(0,i);
        }
    }
    static string QualityText(string text,IEnumerable<Option> choices,int index,bool reset){
        string newline=text.IndexOf('\n')>0&&text[text.IndexOf('\n')-1]=='\r'?"\r\n":"\n";
        // Keep individual line endings, including files edited by both Windows and the runtime.
        var lines=Regex.Split(text,@"(\r?\n)").ToList();
        foreach(var o in choices){
            string token=o.Tokens[index];
            int header=-1,found=-1;
            for(int i=0;i<lines.Count;i+=2){
                if(lines[i].Trim().Equals("["+o.Section+"]",StringComparison.OrdinalIgnoreCase))header=i;
                var m=IniEntry.Match(lines[i]);
                if(!m.Success)continue;
                string key=m.Groups[2].Value;
                if(!key.Equals(o.Key,StringComparison.OrdinalIgnoreCase)&&!key.Equals(o.Alias,StringComparison.OrdinalIgnoreCase))continue;
                found=i;
            }
            if(found>=0){
                var m=IniEntry.Match(lines[found]);
                lines[found]=m.Groups[1].Value+o.Key+m.Groups[3].Value+token+m.Groups[5].Value;
            }else if(!reset){
                if(header<0){
                    if(lines[lines.Count-1]!=""){lines.Add(newline);lines.Add("");}
                    header=lines.Count-1;
                    lines[header]="["+o.Section+"]";
                    lines.Add(newline);lines.Add("");
                }
                lines.InsertRange(header+1,new[]{newline,o.Key+" = "+token});
            }
        }
        return string.Concat(lines);
    }
    bool SaveQuality(Option option,int index){
        string path=QualityPath,dir=Path.GetDirectoryName(path),temp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
        try{
            string source=QualitySource;
            var bytes=File.Exists(source)?File.ReadAllBytes(source):new byte[0];
            bool bom=bytes.Length>=3&&bytes[0]==239&&bytes[1]==187&&bytes[2]==191;
            var encoding=new UTF8Encoding(bom,true);
            string before=encoding.GetString(bytes).TrimStart('\uFEFF');
            var choices=option==null?quality.SelectMany(a=>a):new[]{option};
            string updated=QualityText(before,choices,index,option==null);
            if(updated!=before){
                Directory.CreateDirectory(dir);
                string original=Path.Combine(dir,"settings.before-advanced.ini");
                if(!File.Exists(original))File.WriteAllBytes(original,bytes);
                File.WriteAllText(temp,updated,encoding);
                if(File.Exists(path))File.Replace(temp,path,path+".bak");
                else {File.WriteAllBytes(path+".bak",bytes);File.Move(temp,path);}
            }
            ReadQuality(updated);saveError="";return true;
        }catch(Exception ex){
            saveError="Quality settings not saved. "+ex.Message;
            try{if(File.Exists(temp))File.Delete(temp);}catch(IOException){}catch(UnauthorizedAccessException){}
            return false;
        }
    }
    void ResetQuality(){
        if(MessageBox.Show(this,"Reset all Advanced Graphics settings to game defaults? Your previous settings will be saved in settings.ini.bak.",
            "Reset Advanced Graphics",MessageBoxButtons.YesNo,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)==DialogResult.Yes)
            SaveQuality(null,0);
        Hover(-1);Invalidate();
    }
    void QualityGroup(int group){
        qualityGroup=group;row=0;focus=false;open=false;Hover(-1);Invalidate();
    }
    void DrawQuality(Graphics g){
        LabelAt(g,"Experimental graphics",29,193,385,36,19,light,true);
        LabelAt(g,"Use at your own risk. Changes can cause crashes or missing effects.",29,226,682,26,14,coral,true);
        Button(g,119,"Reset to defaults",742,202,169,38);
        Box(g,line,29,260,882,1);
        for(int i=0;i<qualityNames.Length;i++){
            int y=270+i*37;
            areas[120+i]=new Rectangle(26,y,211,36);
            if(i==qualityGroup||hover==120+i)Box(g,Color.FromArgb(63,31,60),26,y,211,35,5);
            if(i==qualityGroup)Box(g,coral,26,y+4,3,27);
            LabelAt(g,qualityNames[i],40,y,171,35,14,i==qualityGroup?light:muted,true);
            int changed=quality[i].Count(o=>o.Index!=0||o.Custom!=null);
            if(changed>0)LabelAt(g,changed.ToString(),200,y,26,35,13,gold,true,true);
        }
        Box(g,line,252,270,1,478);
        for(int i=0;i<Current.Length;i++)Setting(g,i,274,270+i*39,637,39);
        int selected=hover>=0&&hover<Current.Length?hover:focus?row:-1;
        string help=selected<0?"Changes save automatically and carry over to F10. Choose Default or press Backspace to reset one setting.":Current[selected].Help;
        LabelAt(g,help,274,668,637,82,14,muted,false,false,true);
    }
}
