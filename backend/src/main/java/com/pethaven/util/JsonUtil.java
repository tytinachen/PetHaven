package com.pethaven.util;

import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.SerializationFeature;
import jakarta.servlet.http.HttpServletResponse;

import java.io.IOException;
import java.util.Map;

public class JsonUtil {
    public static final ObjectMapper mapper = new ObjectMapper()
            .disable(SerializationFeature.FAIL_ON_EMPTY_BEANS);

    public static void writeJson(HttpServletResponse resp, int status, Object data) throws IOException {
        resp.setStatus(status);
        resp.setContentType("application/json;charset=UTF-8");
        mapper.writeValue(resp.getWriter(), data);
    }

    public static void ok(HttpServletResponse resp, Object data) throws IOException {
        writeJson(resp, 200, data);
    }

    public static void created(HttpServletResponse resp, Object data) throws IOException {
        writeJson(resp, 201, data);
    }

    public static void error(HttpServletResponse resp, int status, String message) throws IOException {
        writeJson(resp, status, Map.of("error", message));
    }

    public static void badRequest(HttpServletResponse resp, String message) throws IOException {
        error(resp, 400, message);
    }

    public static void forbidden(HttpServletResponse resp) throws IOException {
        error(resp, 403, "권한이 없습니다");
    }

    public static void unauthorized(HttpServletResponse resp) throws IOException {
        error(resp, 401, "로그인이 필요합니다");
    }

    public static void notFound(HttpServletResponse resp) throws IOException {
        error(resp, 404, "찾을 수 없습니다");
    }

    public static <T> T fromJson(String json, Class<T> cls) throws IOException {
        return mapper.readValue(json, cls);
    }

    public static Map<String, Object> readBody(jakarta.servlet.http.HttpServletRequest req) throws IOException {
        return mapper.readValue(req.getInputStream(), Map.class);
    }
}
