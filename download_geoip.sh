#!/bin/bash
mkdir -p data
cd data

# Скачиваем бесплатную базу GeoLite2
curl -L "https://git.io/GeoLite2-Country.mmdb" -o GeoLite2-Country.mmdb

echo "GeoIP database downloaded to data/GeoLite2-Country.mmdb"