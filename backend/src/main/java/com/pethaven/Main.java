package com.pethaven;

import com.pethaven.util.DatabasePool;
import com.pethaven.filter.AuthFilter;
import com.pethaven.filter.CorsFilter;
import com.pethaven.servlet.*;

import org.apache.catalina.Context;
import org.apache.catalina.startup.Tomcat;
import org.apache.tomcat.util.descriptor.web.FilterDef;
import org.apache.tomcat.util.descriptor.web.FilterMap;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import java.io.File;
import java.nio.file.Files;
import java.nio.file.Paths;

public class Main {
    private static final Logger log = LoggerFactory.getLogger(Main.class);

    public static void main(String[] args) throws Exception {
        int port = Integer.parseInt(System.getProperty("server.port", "8080"));

        // Initialize DB pool
        DatabasePool.init();

        Tomcat tomcat = new Tomcat();
        tomcat.setPort(port);
        tomcat.getConnector();

        Context ctx = tomcat.addContext("", new File(".").getAbsolutePath());

        // CORS Filter
        FilterDef corsFilterDef = new FilterDef();
        corsFilterDef.setFilterName("CorsFilter");
        corsFilterDef.setFilterClass(CorsFilter.class.getName());
        ctx.addFilterDef(corsFilterDef);
        FilterMap corsFilterMap = new FilterMap();
        corsFilterMap.setFilterName("CorsFilter");
        corsFilterMap.addURLPattern("/*");
        ctx.addFilterMap(corsFilterMap);

        // Auth Filter
        FilterDef authFilterDef = new FilterDef();
        authFilterDef.setFilterName("AuthFilter");
        authFilterDef.setFilterClass(AuthFilter.class.getName());
        ctx.addFilterDef(authFilterDef);
        FilterMap authFilterMap = new FilterMap();
        authFilterMap.setFilterName("AuthFilter");
        authFilterMap.addURLPattern("/api/*");
        ctx.addFilterMap(authFilterMap);

        // Ensure uploads directories exist
        Files.createDirectories(Paths.get("uploads/pets"));
        Files.createDirectories(Paths.get("uploads/service-records"));
        Files.createDirectories(Paths.get("uploads/reviews"));

        // Serve uploaded files at /uploads/*
        var uploadServlet = Tomcat.addServlet(ctx, "DefaultServlet",
            "org.apache.catalina.servlets.DefaultServlet");
        uploadServlet.addInitParameter("debug", "0");
        uploadServlet.addInitParameter("listings", "false");
        ctx.addServletMappingDecoded("/uploads/*", "DefaultServlet");

        // Register servlets
        addServlet(tomcat, ctx, "AuthServlet", AuthServlet.class, "/api/auth/*");
        addServlet(tomcat, ctx, "UserServlet", UserServlet.class, "/api/users/*");
        addServlet(tomcat, ctx, "PetServlet", PetServlet.class, "/api/pets/*");
        addServlet(tomcat, ctx, "ServiceServlet", ServiceServlet.class, "/api/services/*");
        addServlet(tomcat, ctx, "LodgingRoomServlet", LodgingRoomServlet.class, "/api/rooms/*");
        addServlet(tomcat, ctx, "AppointmentServlet", AppointmentServlet.class, "/api/appointments/*");
        addServlet(tomcat, ctx, "ServiceItemServlet", ServiceItemServlet.class, "/api/service-items/*");
        addServlet(tomcat, ctx, "ServiceRecordServlet", ServiceRecordServlet.class, "/api/service-records/*");
        addServlet(tomcat, ctx, "IncidentServlet", IncidentServlet.class, "/api/incidents/*");
        addServlet(tomcat, ctx, "PaymentServlet", PaymentServlet.class, "/api/payments/*");
        addServlet(tomcat, ctx, "ConsultationServlet", ConsultationServlet.class, "/api/consultations/*");
        addServlet(tomcat, ctx, "ReviewServlet", ReviewServlet.class, "/api/reviews/*");
        addServlet(tomcat, ctx, "AuditLogServlet", AuditLogServlet.class, "/api/audit-logs/*");
        addServlet(tomcat, ctx, "GroomerServlet", GroomerServlet.class, "/api/groomers/*");
        addServlet(tomcat, ctx, "ReportsServlet", ReportsServlet.class, "/api/reports/*");
        addServlet(tomcat, ctx, "ClosureServlet", ClosureServlet.class, "/api/closures/*");
        addServlet(tomcat, ctx, "HealthServlet", HealthServlet.class, "/health");

        tomcat.start();
        log.info("Pet Haven backend started on port {}", port);

        // 啟動「待客戶確認 → 24h 前自動接受」排程（每 5 分鐘檢查一次）
        com.pethaven.util.PendingConfirmationScheduler.start();

        tomcat.getServer().await();
    }

    private static void addServlet(Tomcat tomcat, Context ctx, String name, Class<?> cls, String pattern) {
        Tomcat.addServlet(ctx, name, cls.getName());
        ctx.addServletMappingDecoded(pattern, name);
    }
}
