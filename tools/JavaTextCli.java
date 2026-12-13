import java.io.*;
import java.nio.charset.StandardCharsets;
import org.alex73.fanetyka.impl.FanetykaText;

class JavaTextCli {
 public static void main(String[] args) throws Exception {
  try(var in=new BufferedReader(new InputStreamReader(System.in,StandardCharsets.UTF_8));
      var out=new BufferedWriter(new OutputStreamWriter(System.out,StandardCharsets.UTF_8))){
   String line;
   while((line=in.readLine())!=null){out.write(new FanetykaText(line).ipa);out.newLine();}
  }
 }
}
