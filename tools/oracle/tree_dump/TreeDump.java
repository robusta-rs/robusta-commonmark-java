import java.io.IOException;
import java.io.PrintStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

import org.commonmark.Extension;
import org.commonmark.ext.gfm.alerts.Alert;
import org.commonmark.ext.gfm.alerts.AlertsExtension;
import org.commonmark.ext.gfm.strikethrough.StrikethroughExtension;
import org.commonmark.ext.gfm.tables.TableCell;
import org.commonmark.ext.gfm.tables.TablesExtension;
import org.commonmark.node.*;
import org.commonmark.parser.IncludeSourceSpans;
import org.commonmark.parser.Parser;
import org.commonmark.testutil.example.Example;
import org.commonmark.testutil.example.ExampleReader;

/**
 * Prints the node tree that commonmark-java builds for each example of a file in the format of the CommonMark spec.
 *
 * {@code tests/integration/common/tree_dump.rs} prints the port's trees the same way.
 */
public class TreeDump {
    /** Arguments: the file and, to only read its examples for an extension, the info of those, e.g. {@code table}. */
    public static void main(String[] args) throws IOException {
        var out = new PrintStream(System.out, false, StandardCharsets.UTF_8);
        String info = args.length > 1 ? args[1] : "";
        Parser parser = Parser.builder()
                .extensions(extensions(info))
                .includeSourceSpans(IncludeSourceSpans.BLOCKS_AND_INLINES)
                .build();
        List<Example> examples = ExampleReader.readExamples(Path.of(args[0]).toUri().toURL()).stream()
                .filter(example -> example.getInfo().contains(info))
                .toList();
        for (int i = 0; i < examples.size(); i++) {
            out.print("example " + (i + 1) + "\n");
            out.print(dump(parser.parse(examples.get(i).getSource()), examples.get(i).getSource()));
        }
        out.flush();
    }

    private static List<Extension> extensions(String info) {
        return switch (info) {
            case "table" -> List.of(TablesExtension.create());
            case "alert" -> List.of(AlertsExtension.create());
            case "strikethrough" -> List.of(StrikethroughExtension.create());
            default -> List.of();
        };
    }

    public static String dump(Node document, String source) {
        var sb = new StringBuilder();
        dump(document, source, 1, sb);
        return sb.toString();
    }

    private static void dump(Node node, String source, int depth, StringBuilder sb) {
        sb.append("  ".repeat(depth)).append(node.getClass().getSimpleName());
        for (String attribute : attributes(node)) {
            sb.append(' ').append(attribute);
        }
        if (!node.getSourceSpans().isEmpty()) {
            sb.append(" @");
            for (SourceSpan span : node.getSourceSpans()) {
                sb.append(' ').append(span(span, source));
            }
        }
        sb.append('\n');
        for (Node child = node.getFirstChild(); child != null; child = child.getNext()) {
            dump(child, source, depth + 1, sb);
        }
    }

    private static List<String> attributes(Node node) {
        var attributes = new ArrayList<String>();
        if (node instanceof BulletList list) {
            attributes.add("tight=" + list.isTight());
            attributes.add("marker=" + quote(list.getMarker()));
        } else if (node instanceof OrderedList list) {
            attributes.add("tight=" + list.isTight());
            attributes.add("markerStartNumber=" + list.getMarkerStartNumber());
            attributes.add("markerDelimiter=" + quote(list.getMarkerDelimiter()));
        } else if (node instanceof ListItem item) {
            attributes.add("markerIndent=" + item.getMarkerIndent());
            attributes.add("contentIndent=" + item.getContentIndent());
        } else if (node instanceof FencedCodeBlock block) {
            attributes.add("fenceCharacter=" + quote(block.getFenceCharacter()));
            attributes.add("openingFenceLength=" + block.getOpeningFenceLength());
            attributes.add("closingFenceLength=" + block.getClosingFenceLength());
            attributes.add("fenceIndent=" + block.getFenceIndent());
            attributes.add("info=" + quote(block.getInfo()));
            attributes.add("literal=" + quote(block.getLiteral()));
        } else if (node instanceof IndentedCodeBlock block) {
            attributes.add("literal=" + quote(block.getLiteral()));
        } else if (node instanceof HtmlBlock block) {
            attributes.add("literal=" + quote(block.getLiteral()));
        } else if (node instanceof HtmlInline inline) {
            attributes.add("literal=" + quote(inline.getLiteral()));
        } else if (node instanceof ThematicBreak thematicBreak) {
            attributes.add("literal=" + quote(thematicBreak.getLiteral()));
        } else if (node instanceof Heading heading) {
            attributes.add("level=" + heading.getLevel());
        } else if (node instanceof LinkReferenceDefinition definition) {
            attributes.add("label=" + quote(definition.getLabel()));
            attributes.add("destination=" + quote(definition.getDestination()));
            attributes.add("title=" + quote(definition.getTitle()));
        } else if (node instanceof Link link) {
            attributes.add("destination=" + quote(link.getDestination()));
            attributes.add("title=" + quote(link.getTitle()));
        } else if (node instanceof Image image) {
            attributes.add("destination=" + quote(image.getDestination()));
            attributes.add("title=" + quote(image.getTitle()));
        } else if (node instanceof Delimited delimited) {
            attributes.add("openingDelimiter=" + quote(delimited.getOpeningDelimiter()));
            attributes.add("closingDelimiter=" + quote(delimited.getClosingDelimiter()));
        } else if (node instanceof Text text) {
            attributes.add("literal=" + quote(text.getLiteral()));
        } else if (node instanceof Code code) {
            attributes.add("literal=" + quote(code.getLiteral()));
        } else if (node instanceof Alert alert) {
            attributes.add("type=" + quote(alert.getType()));
        } else if (node instanceof TableCell cell) {
            attributes.add("header=" + cell.isHeader());
            attributes.add("alignment=" + cell.getAlignment());
            attributes.add("width=" + cell.getWidth());
        }
        return attributes;
    }

    /** {@code line:column/input+length}, with all but the line in UTF-8 bytes, as the port counts them. */
    private static String span(SourceSpan span, String source) {
        int input = span.getInputIndex();
        int column = utf8Length(source, input - span.getColumnIndex(), input);
        int length = utf8Length(source, input, input + span.getLength());
        return span.getLineIndex() + ":" + column + "/" + utf8Length(source, 0, input) + "+" + length;
    }

    private static int utf8Length(String source, int beginIndex, int endIndex) {
        return source.substring(beginIndex, endIndex).getBytes(StandardCharsets.UTF_8).length;
    }

    private static String quote(String s) {
        if (s == null) {
            return "null";
        }
        return '"' + s.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n").replace("\r", "\\r")
                .replace("\t", "\\t") + '"';
    }
}
