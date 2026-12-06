# CI

Los workflows están en `ci/` para poder publicar el repositorio con un token
que no tenga el scope `workflow`.

Para activarlos:

1. Copia `ci/build-linux.yml` y `ci/build-windows.yml` a `.github/workflows/`.
2. Autoriza el scope necesario:

   ```sh
   gh auth refresh -h github.com -s workflow
   ```

3. Haz commit y push.

No son necesarios para usar el lanzador: los binarios se pueden compilar con
`build-appimage.sh` y `windows/build-windows.sh`.
