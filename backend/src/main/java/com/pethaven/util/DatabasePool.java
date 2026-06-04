package com.pethaven.util;

import com.zaxxer.hikari.HikariConfig;
import com.zaxxer.hikari.HikariDataSource;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import javax.sql.DataSource;
import java.sql.Connection;
import java.sql.SQLException;

public class DatabasePool {
    private static final Logger log = LoggerFactory.getLogger(DatabasePool.class);
    private static HikariDataSource dataSource;

    public static void init() {
        String host = System.getProperty("db.host", "localhost");
        String port = System.getProperty("db.port", "5432");
        String db   = System.getProperty("db.name", "pet_haven");
        String user = System.getProperty("db.user", "postgres");
        String pass = System.getProperty("db.password", "postgres");

        HikariConfig config = new HikariConfig();
        config.setJdbcUrl("jdbc:postgresql://" + host + ":" + port + "/" + db);
        config.setUsername(user);
        config.setPassword(pass);
        config.setMaximumPoolSize(10);
        config.setMinimumIdle(2);
        config.setConnectionTimeout(5000);
        config.setIdleTimeout(300000);
        config.setMaxLifetime(1200000);

        dataSource = new HikariDataSource(config);
        log.info("Database pool initialized: {}", config.getJdbcUrl());
    }

    public static Connection getConnection() throws SQLException {
        return dataSource.getConnection();
    }

    public static DataSource getDataSource() {
        return dataSource;
    }
}
