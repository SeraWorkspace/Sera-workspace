package io.github.feur25.seraplot;

import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.stream.Collectors;

public final class SeraPlotException extends IllegalStateException {

    private static final long serialVersionUID = 1L;

    private final transient Map<?, ?> fields;

    private SeraPlotException(Map<?, ?> fields) {
        super(fields.containsKey("message") ? text(fields, "message") : text(fields, "problem"));
        this.fields = fields;
    }

    static SeraPlotException last() {
        String error = Api.lastError();

        return of(error.isEmpty() ? null : Json.parse(error));
    }

    private static SeraPlotException of(Object parsed) {
        return new SeraPlotException(parsed instanceof Map ? (Map<?, ?>) parsed : Collections.emptyMap());
    }

    private static String text(Map<?, ?> fields, String name) {
        Object value = fields == null ? null : fields.get(name);

        return value instanceof String ? (String) value : "";
    }

    public String getCode() {
        return text(fields, "code");
    }

    public String getName() {
        return text(fields, "class");
    }

    public String getFunction() {
        return text(fields, "function");
    }

    public String getVariant() {
        return text(fields, "variant");
    }

    public String getArgument() {
        return text(fields, "argument");
    }

    public String getProblem() {
        return text(fields, "problem");
    }

    public String getReceived() {
        return text(fields, "received");
    }

    public String getExpected() {
        return text(fields, "expected");
    }

    public String getFix() {
        return text(fields, "fix");
    }

    public List<String> getChoices() {
        Object choices = fields == null ? null : fields.get("choices");

        return choices == null ? Collections.emptyList() : Json.asList(choices, String.class);
    }

    public List<SeraPlotException> getOthers() {
        Object others = fields == null ? null : fields.get("others");

        if (!(others instanceof List)) {
            return Collections.emptyList();
        }

        return ((List<?>) others).stream()
            .map(SeraPlotException::of)
            .collect(Collectors.toList());
    }
}
