package com.oxide.client;

import android.app.NativeActivity;
import android.content.Intent;
import android.database.Cursor;
import android.net.Uri;
import android.provider.OpenableColumns;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

/** NativeActivity subclass that adds the Storage Access Framework pack picker. */
public class OxideActivity extends NativeActivity {
    private static final int REQUEST_PICK_PACK = 0x4f58;
    private static final String RESULT = "pack-pick-result.txt";
    private static final String TEMP = "pack-import.tmp";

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
        runOnUiThread(new Runnable() {
            @Override public void run() {
                try {
                    File dir = getFilesDir();
                    new File(dir, RESULT).delete();
                    new File(dir, RESULT + ".tmp").delete();
                    new File(dir, TEMP).delete();
                    Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
                    intent.addCategory(Intent.CATEGORY_OPENABLE);
                    intent.setType("*/*");
                    startActivityForResult(intent, REQUEST_PICK_PACK);
                } catch (Exception e) {
                    writeResult("ERROR: " + e.getMessage());
                }
            }
        });
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != REQUEST_PICK_PACK) return;
        Uri uri = (resultCode == RESULT_OK && data != null) ? data.getData() : null;
        if (uri == null) {
            writeResult("CANCEL");
        } else {
            final Uri picked = uri;
            new Thread(new Runnable() {
                @Override public void run() { copyPicked(picked); }
            }, "oxide-pack-pick").start();
        }
    }

    private void copyPicked(Uri uri) {
        File dir = getFilesDir();
        File temp = new File(dir, TEMP);
        String name = "Imported Pack.zip";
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
            writeResult("OK\n" + name);
        } catch (Exception e) {
            try { if (out != null) out.close(); } catch (Exception ignored) {}
            try { if (in != null) in.close(); } catch (Exception ignored) {}
            temp.delete();
            writeResult("ERROR: " + e.getMessage());
        }
    }

    private void writeResult(String text) {
        File dir = getFilesDir();
        File part = new File(dir, RESULT + ".tmp");
        File done = new File(dir, RESULT);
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
