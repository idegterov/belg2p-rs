// Derived from Belarus/BelG2P WordsInfo.java and FanetykaSpisTest.java.
// LGPL-3.0-only; upstream author Aleś Bułojčyk.
import java.io.*;
import java.nio.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import morfologik.fsa.*;
import org.alex73.fanetyka.impl.*;
import org.alex73.fanetyka.impl.str.ToStringIPA;

class UpstreamExport {
    static final String[] KINDS = {"prefix", "change", "phonetic", "ka"};
    public static void main(String[] args) throws Exception {
        Path upstream = Path.of(args[0]), output = Path.of(args[1]);
        Files.createDirectories(output);
        exportDictionary(upstream, output);
        exportOracle(upstream, output);
    }
    static void exportDictionary(Path upstream, Path output) throws Exception {
        Path resource = upstream.resolve("src/main/resources/org/alex73/fanetyka/impl/grammardb_info.fsa");
        try (DataInputStream in = new DataInputStream(Files.newInputStream(resource));
             BufferedWriter out = Files.newBufferedWriter(output.resolve("dictionary.tsv"), StandardCharsets.UTF_8)) {
            for (String kind : KINDS) {
                int size = in.readInt();
                if (size <= 0) throw new IOException("invalid automaton length");
                byte[] chunk = in.readNBytes(size);
                if (chunk.length != size) throw new EOFException();
                FSA fsa = FSA.read(new ByteArrayInputStream(chunk));
                ByteSequenceIterator it = new ByteSequenceIterator(fsa, fsa.getRootNode());
                int count = 0;
                while (it.hasNext()) {
                    ByteBuffer buf = it.next();
                    byte[] seq = new byte[buf.remaining()];
                    buf.get(seq);
                    int sep = 0;
                    while (sep < seq.length && seq[sep] != ';') sep++;
                    if (sep == 0 || sep == seq.length) throw new IOException("invalid key");
                    String key = WordsInfo.decodeCp1251(seq, 0, sep);
                    String value = kind.equals("phonetic")
                        ? WordsInfo.decodeUTF8(seq, sep+1, seq.length-sep-1)
                        : WordsInfo.decodeCp1251(seq, sep+1, seq.length-sep-1);
                    if (key.matches("(?s).*[\\t\\r\\n].*") || value.matches("(?s).*[\\t\\r\\n].*"))
                        throw new IOException("unexpected TSV control character");
                    out.write(kind + "\t" + key + "\t" + value + "\n");
                    count++;
                }
                if (count == 0) throw new IOException("empty automaton: " + kind);
                System.out.println(kind + ": " + count);
            }
            if (in.read() != -1) throw new IOException("trailing data");
        }
    }
    static void exportOracle(Path upstream, Path output) throws Exception {
        Path corpus = upstream.resolve("src/test/resources/org/alex73/fanetyka/impl/check");
        Set<String> skip = new HashSet<>(Files.readAllLines(corpus.resolve("spraudzanaSkip.txt")));
        FanetykaConfig config = new FanetykaConfig();
        int count = 0;
        try (BufferedWriter out = Files.newBufferedWriter(output.resolve("oracle.tsv"), StandardCharsets.UTF_8)) {
            for (String row : Files.readAllLines(corpus.resolve("spraudzana.txt"))) {
                int sep = row.indexOf("=>");
                if (sep < 0) throw new IOException("malformed corpus row: " + row);
                String input = row.substring(0, sep).trim()
                    .replaceFirst("^\\[?[0-9]+[абab]?\\.\\]?", "").trim()
                    .replace('%', '\u0301').replace("ё", "ё\u0301")
                    .replace("\u0301\u0301", "\u0301").replace('\'', '\u02bc')
                    .replace("!", "").replace("?", "").replace("@", "");
                if (skip.contains(input)) continue;
                Fanetyka3 engine = new Fanetyka3(config);
                engine.calcFanetyka(new ArrayList<>(Arrays.asList(input.split("\\s+"))));
                String ipa = engine.toString(new ToStringIPA());
                if (input.matches("(?s).*[\\t\\r\\n].*") || ipa.matches("(?s).*[\\t\\r\\n].*"))
                    throw new IOException("unexpected oracle control character");
                out.write(input + "\t" + ipa + "\n");
                count++;
            }
        }
        if (count == 0) throw new IOException("empty oracle");
        System.out.println("oracle: " + count);
    }
}
