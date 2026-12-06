FROM debian:stretch
LABEL maintainer="Kunoda Developers <dev@halahkun.com>"
LABEL description="Dockerised KunodaCore, built from Travis"

RUN apt-get update && apt-get -y upgrade && apt-get clean && rm -fr /var/cache/apt/*

COPY bin/* /usr/bin/
