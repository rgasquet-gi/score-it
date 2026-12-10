# Score It with Podman Quadlet

Quadlet turns these files into systemd services. Rootless setup:

```sh
mkdir -p ~/.config/containers/systemd ~/.config/score-it
cp deploy/quadlet/score-it* ~/.config/containers/systemd/
cp deploy/quadlet/score-it.env.example ~/.config/score-it/score-it.env   # then edit it
openssl rand -base64 24 | podman secret create score-it-db-password -
systemctl --user daemon-reload
systemctl --user start score-it.service
loginctl enable-linger "$USER"   # keep running after logout
```

Open <http://localhost:8080>. Updates: `podman auto-update` (the images are
labelled `AutoUpdate=registry`).

For a system-wide installation, copy the files to `/etc/containers/systemd/`
and use `systemctl` without `--user`.

Full guide: <https://rgasquet-gi.github.io/score-it/deploy/quadlet.html>.
