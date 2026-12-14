using System;
using System.IO;
class Probe {
 static void Main(string[] args){
    if(args[0]=="prewarm"){Console.Error.WriteLine("prewarm: 352/800 pipelines (50 compiled, 302 cached, 448 waiting)");System.Threading.Thread.Sleep(1800);return;}
    string line=string.Join(" ",args);
    foreach(var key in new[]{"CONTROLS","PROMPTS","FRAME_RATE","AMD_GEN","KILLS_GO_ON","PERF_OVERLAY","RESOLUTION","UPSCALER","UPSCALER_SCALE","HUD_SCALE","FRAME_GENERATION"})line+=" "+key+"="+Environment.GetEnvironmentVariable("LARP_"+key);
    foreach(var key in new[]{"FSR_PATH","DLSS_PATH","XESS_PATH","ANTILAG2","ANTILAG2_FG","WAIT_SPIN_US"})line+=" "+key+"="+Environment.GetEnvironmentVariable("LARP_"+key);
    foreach(var key in new[]{"FEED_DIRECT","COPY_ON_GRAPHICS","SHARPENING","STREAM_AUTO"})line+=" "+key+"="+Environment.GetEnvironmentVariable("LARP_"+key);
    File.WriteAllText("probe.txt",line);System.Threading.Thread.Sleep(600);
 }
}
