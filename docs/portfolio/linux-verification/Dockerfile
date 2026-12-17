FROM node:24-bookworm AS node
FROM maven:3.9.9-eclipse-temurin-17 AS maven
FROM rust:1.100.0-bookworm
COPY --from=node /usr/local/ /usr/local/
COPY --from=maven /opt/java/openjdk /opt/java/openjdk
COPY --from=maven /usr/share/maven /usr/share/maven
ENV JAVA_HOME=/opt/java/openjdk
ENV PATH=/opt/java/openjdk/bin:/usr/share/maven/bin:$PATH
WORKDIR /work/source
