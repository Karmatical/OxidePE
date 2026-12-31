package com.oxide.client;

import android.app.NativeActivity;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

/** NativeActivity subclass with Storage Access Framework pickers for packs and worlds. */
public class OxideActivity extends NativeActivity {
    private static final int REQUEST_PICK_PACK = 0x4f58;
    private static final int REQUEST_IMPORT_WORLD = 0x4f59;
    private static final int REQUEST_EXPORT_WORLD = 0x4f5a;

    private static final String PACK_RESULT = "pack-pick-result.txt";
    private static final String PACK_TEMP = "pack-import.tmp";
    private static final String WORLD_IMPORT_RESULT = "world-import-result.txt";
    private static final String WORLD_IMPORT_TEMP = "world-import.tmp";
    private static final String WORLD_EXPORT_RESULT = "world-export-result.txt";

    private String pendingExportSource;

    /** Called over JNI when the Rust side leaves the activity after backgrounding.
     * Finishing (and removing) the task avoids leaving a dead NativeActivity in
     * recents whose native loop has already returned. */
    public void quit() {
        runOnUiThread(new Runnable() {
            @Override public void run() {
                if (android.os.Build.VERSION.SDK_INT >= 21) {
                    finishAndRemoveTask();
                } else {
                    finish();
                }
            }
        });
    }

    /** Called over JNI from the Rust worker when the player taps Import Pack. */
    public void pickPack() {
        startPicker(REQUEST_PICK_PACK, PACK_RESULT, PACK_TEMP);
    }

    /** Called over JNI when the player taps Import World. */
    public void pickWorldImport() {
        startPicker(REQUEST_IMPORT_WORLD, WORLD_IMPORT_RESULT, WORLD_IMPORT_TEMP);
    }

    private void startPicker(final int requestCode, final String resultName, final String tempName) {
        runOnUiThread(new Runnable() {
            @Override public void run() {
                try {
                    File dir = getFilesDir();
                    new File(dir, resultName).delete();
                    new File(dir, resultName + ".tmp").delete();
                    new File(dir, tempName).delete();
                    Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                    intent.addCategory(Intent.CATEGORY_OPENABLE);
                    intent.setType("*/*");
                    startActivityForResult(intent, requestCode);
                } catch (Exception e) {
                    writeResult(resultName, "ERROR: " + e.getMessage());
                }
            }
        });
    }

    /** Called over JNI when the player taps Export World; the Rust side has
     * already written the ZIP to sourcePath. Opens the system Save-As picker. */
    public void exportWorld(final String sourcePath, final String suggestedName) {
        runOnUiThread(new Runnable() {
            @Override public void run() {
                try {
                    File dir = getFilesDir();
                    new File(dir, WORLD_EXPORT_RESULT).delete();
                    new File(dir, WORLD_EXPORT_RESULT + ".tmp").delete();
                    pendingExportSource = sourcePath;
                    Intent intent = new Intent(Intent.ACTION_CREATE_DOCUMENT);
                    intent.addCategory(Intent.CATEGORY_OPENABLE);
                    intent.setType("application/zip");
                    intent.putExtra(Intent.EXTRA_TITLE, suggestedName);
                    startActivityForResult(intent, REQUEST_EXPORT_WORLD);
                } catch (Exception e) {
                    writeResult(WORLD_EXPORT_RESULT, "ERROR: " + e.getMessage());
                }
            }
        });
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != REQUEST_PICK_PACK
                && requestCode != REQUEST_IMPORT_WORLD
                && requestCode != REQUEST_EXPORT_WORLD) return;
        Uri uri = (resultCode == RESULT_OK && data != null) ? data.getData() : null;
        if (requestCode == REQUEST_EXPORT_WORLD) {
            final Uri target = uri;
            final String source = pendingExportSource;
            pendingExportSource = null;
            if (target == null || source == null) {
                writeResult(WORLD_EXPORT_RESULT, "CANCEL");
            } else {
                new Thread(new Runnable() {
                    @Override public void run() { copyToUri(target, source); }
                }, "oxide-world-export").start();
            }
            return;
        }
        final int code = requestCode;
        final Uri picked = uri;
        if (picked == null) {
            writeResult(code == REQUEST_PICK_PACK ? PACK_RESULT : WORLD_IMPORT_RESULT, "CANCEL");
        } else {
            new Thread(new Runnable() {
                @Override public void run() {
                    if (code == REQUEST_PICK_PACK) {
                        copyPicked(picked, PACK_TEMP, PACK_RESULT);
                    } else {
                        copyPicked(picked, WORLD_IMPORT_TEMP, WORLD_IMPORT_RESULT);
                    }
                }
            }, "oxide-document-pick").start();
        }
    }

    private void copyPicked(Uri uri, String tempName, String resultName) {
        File dir = getFilesDir();
        File temp = new File(dir, tempName);
        String name = "imported.zip";
        InputStream in = null;
        OutputStream out = null;
        try {
            Cursor cursor = getContentResolver().query(
                uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null);
            if (cursor != null) {
                try {
                    if (cursor.moveToFirst()) {
                        int index = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                        if (index >= 0) {
                            String value = cursor.getString(index);
                            if (value != null && value.trim().length() > 0) name = value;
                        }
                    }
                } finally {
                    cursor.close();
                }
            }
            in = getContentResolver().openInputStream(uri);
            if (in == null) throw new Exception("cannot open the selected file");
            out = new FileOutputStream(temp);
            byte[] buffer = new byte[65536];
            int read;
            while ((read = in.read(buffer)) > 0) out.write(buffer, 0, read);
            out.close();
            out = null;
            in.close();
            in = null;
            writeResult(resultName, "OK\n" + name);
        } catch (Exception e) {
            try { if (out != null) out.close(); } catch (Exception ignored) {}
            try { if (in != null) in.close(); } catch (Exception ignored) {}
            temp.delete();
            writeResult(resultName, "ERROR: " + e.getMessage());
        }
    }

    private void copyToUri(Uri uri, String sourcePath) {
        InputStream in = null;
        OutputStream out = null;
        try {
            in = new FileInputStream(sourcePath);
            out = getContentResolver().openOutputStream(uri);
            if (out == null) throw new Exception("cannot open the selected destination");
            byte[] buffer = new byte[65536];
            int read;
            while ((read = in.read(buffer)) > 0) out.write(buffer, 0, read);
            out.close();
            out = null;
            in.close();
            in = null;
            writeResult(WORLD_EXPORT_RESULT, "OK");
        } catch (Exception e) {
            try { if (out != null) out.close(); } catch (Exception ignored) {}
            try { if (in != null) in.close(); } catch (Exception ignored) {}
            writeResult(WORLD_EXPORT_RESULT, "ERROR: " + e.getMessage());
        }
    }

    private void writeResult(String resultName, String text) {
        File dir = getFilesDir();
        File part = new File(dir, resultName + ".tmp");
        File done = new File(dir, resultName);
        FileOutputStream out = null;
        try {
            out = new FileOutputStream(part);
            out.write(text.getBytes("UTF-8"));
            out.close();
            out = null;
            if (!part.renameTo(done)) {
                done.delete();
                part.renameTo(done);
            }
        } catch (Exception ignored) {
            try { if (out != null) out.close(); } catch (Exception ignored2) {}
        }
    }
}
