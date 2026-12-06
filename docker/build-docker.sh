#!/usr/bin/env bash

export LC_ALL=C

DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
cd $DIR/.. || exit

DOCKER_IMAGE=${DOCKER_IMAGE:-kunoda/kunodad-develop}
DOCKER_TAG=${DOCKER_TAG:-latest}

BUILD_DIR=${BUILD_DIR:-.}

rm docker/bin/*
mkdir docker/bin
cp $BUILD_DIR/src/kunodad docker/bin/
cp $BUILD_DIR/src/kunoda-cli docker/bin/
cp $BUILD_DIR/src/kunoda-tx docker/bin/
strip docker/bin/kunodad
strip docker/bin/kunoda-cli
strip docker/bin/kunoda-tx

docker build --pull -t $DOCKER_IMAGE:$DOCKER_TAG -f docker/Dockerfile docker
