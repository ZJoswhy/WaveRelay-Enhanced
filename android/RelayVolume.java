import java.lang.reflect.Method;
import java.io.File;
public class RelayVolume {
    public static void main(String[] args) throws Exception {
        File server = new File("/proc/" + Integer.parseInt(args[0]));
        if (!server.exists()) throw new IllegalStateException("No relay");
        Class<?> binder = Class.forName("android.os.IBinder");
        Object token = Class.forName("android.os.Binder").getConstructor().newInstance();
        Object service = Class.forName("android.os.ServiceManager").getMethod("getService", String.class).invoke(null,"audio");
        Object audio = Class.forName("android.media.IAudioService$Stub").getMethod("asInterface",binder).invoke(null,service);
        Class<?> sys=Class.forName("android.media.AudioSystem");
        Method route=sys.getMethod("getDevicesForStream",int.class);
        Method set=sys.getMethod("setStreamVolumeIndexAS",int.class,int.class,int.class);
        Class<?> api=Class.forName("android.media.IAudioService");
        Method level=api.getMethod("getStreamVolume",int.class);
        int max=(Integer)api.getMethod("getStreamMaxVolume",int.class).invoke(audio,3);
        if(max!=15) return;
        int last=-1, count=0, burst=0;
        final int mix=32768;
        try {
            while(server.exists() && (Integer)route.invoke(null,3)==mix){
                int current=(Integer)level.invoke(audio,3);
                if(current!=last) burst=20;
                if(burst>0 || count++%20==0){
                    if(burst>0) burst--;
                    if((Integer)set.invoke(null,3,max,mix)!=0) return;
                    if(last<0) System.out.println("READY");
                    last=current;
                }
                if(args.length>1) break;
                Thread.sleep(45);
            }
        } finally {
            if(last>=0 && last<=max) set.invoke(null,3,last,mix);
        }
    }
}
