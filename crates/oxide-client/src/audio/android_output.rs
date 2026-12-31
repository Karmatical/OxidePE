//! Android sound output: an OpenSL ES streaming player fed by a rodio mixer.
//!
//! cpal's Android backend links AAudio, which needs Android 8 (API 26), while
//! OxidePE's floor is Android 4.4 (API 19). OpenSL ES has existed since API 9,
//! so the same rodio mixer, sinks and spatial gains are drained through an
//! OpenSL ES Android simple buffer queue here instead.

use rodio::mixer::{Mixer, MixerSource, mixer};
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

type SlUint32 = u32;
type SlBoolean = u32;
type SlResult = u32;
type SlInterfaceId = *const SlInterfaceIdOpaque;
type SlObjectItf = *const *const SlObjectItfVtable;
type SlEngineItf = *const *const SlEngineItfVtable;
type SlPlayItf = *const *const SlPlayItfVtable;
type SlAndroidSimpleBufferQueueItf = *const *const SlAndroidSimpleBufferQueueItfVtable;
type SlBufferQueueCallback =
    Option<unsafe extern "C" fn(SlAndroidSimpleBufferQueueItf, *mut c_void)>;

/// The OpenSL ES interface-id struct is opaque to us; only its address is used.
#[repr(C)]
pub struct SlInterfaceIdOpaque {
    _private: [u8; 0],
}

#[repr(C)]
struct SlObjectItfVtable {
    realize: Option<unsafe extern "C" fn(SlObjectItf, SlBoolean) -> SlResult>,
    resume: *const c_void,
    get_state: *const c_void,
    get_interface:
        Option<unsafe extern "C" fn(SlObjectItf, SlInterfaceId, *mut c_void) -> SlResult>,
    register_callback: *const c_void,
    abort_async_operation: *const c_void,
    destroy: Option<unsafe extern "C" fn(SlObjectItf)>,
}

#[repr(C)]
struct SlEngineItfVtable {
    create_led_device: *const c_void,
    create_vibra_device: *const c_void,
    create_audio_player: Option<
        unsafe extern "C" fn(
            SlEngineItf,
            *mut SlObjectItf,
            *mut SlDataSource,
            *mut SlDataSink,
            SlUint32,
            *const SlInterfaceId,
            *const SlBoolean,
        ) -> SlResult,
    >,
    create_audio_recorder: *const c_void,
    create_midi_player: *const c_void,
    create_listener: *const c_void,
    create_3d_group: *const c_void,
    create_output_mix: Option<
        unsafe extern "C" fn(
            SlEngineItf,
            *mut SlObjectItf,
            SlUint32,
            *const SlInterfaceId,
            *const SlBoolean,
        ) -> SlResult,
    >,
}

#[repr(C)]
struct SlPlayItfVtable {
    set_play_state: Option<unsafe extern "C" fn(SlPlayItf, SlUint32) -> SlResult>,
}

#[repr(C)]
struct SlAndroidSimpleBufferQueueItfVtable {
    enqueue: Option<
        unsafe extern "C" fn(SlAndroidSimpleBufferQueueItf, *const c_void, SlUint32) -> SlResult,
    >,
    clear: Option<unsafe extern "C" fn(SlAndroidSimpleBufferQueueItf) -> SlResult>,
    get_state: *const c_void,
    register_callback: Option<
        unsafe extern "C" fn(
            SlAndroidSimpleBufferQueueItf,
            SlBufferQueueCallback,
            *mut c_void,
        ) -> SlResult,
    >,
}

#[repr(C)]
struct SlDataLocatorAndroidSimpleBufferQueue {
    locator_type: SlUint32,
    num_buffers: SlUint32,
}

#[repr(C)]
struct SlDataFormatPcm {
    format_type: SlUint32,
    num_channels: SlUint32,
    samples_per_sec: SlUint32,
    bits_per_sample: SlUint32,
    container_size: SlUint32,
    channel_mask: SlUint32,
    endianness: SlUint32,
}

#[repr(C)]
struct SlDataLocatorOutputMix {
    locator_type: SlUint32,
    output_mix: SlObjectItf,
}

#[repr(C)]
struct SlDataSource {
    locator: *mut c_void,
    format: *mut c_void,
}

#[repr(C)]
struct SlDataSink {
    locator: *mut c_void,
    format: *mut c_void,
}

const SL_RESULT_SUCCESS: SlResult = 0;
const SL_BOOLEAN_FALSE: SlBoolean = 0;
const SL_BOOLEAN_TRUE: SlBoolean = 1;
const SL_DATALOCATOR_ANDROIDSIMPLEBUFFERQUEUE: SlUint32 = 0x8000_07BD;
const SL_DATAFORMAT_PCM: SlUint32 = 2;
const SL_SAMPLINGRATE_48: SlUint32 = 48_000_000;
const SL_PCMSAMPLEFORMAT_FIXED_16: SlUint32 = 16;
const SL_SPEAKER_FRONT_LEFT: SlUint32 = 1;
const SL_SPEAKER_FRONT_RIGHT: SlUint32 = 2;
const SL_BYTEORDER_LITTLEENDIAN: SlUint32 = 2;
const SL_DATALOCATOR_OUTPUTMIX: SlUint32 = 4;
const SL_PLAYSTATE_STOPPED: SlUint32 = 1;
const SL_PLAYSTATE_PAUSED: SlUint32 = 2;
const SL_PLAYSTATE_PLAYING: SlUint32 = 3;
const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: u16 = 2;
const BUFFER_FRAMES: usize = 1024;
const BUFFER_COUNT: usize = 3;

#[link(name = "OpenSLES")]
unsafe extern "C" {
    fn slCreateEngine(
        engine: *mut SlObjectItf,
        num_options: SlUint32,
        options: *const c_void,
        num_interfaces: SlUint32,
        interface_ids: *const SlInterfaceId,
        interface_required: *const SlBoolean,
    ) -> SlResult;
    static SL_IID_ENGINE: SlInterfaceId;
    static SL_IID_PLAY: SlInterfaceId;
    static SL_IID_ANDROIDSIMPLEBUFFERQUEUE: SlInterfaceId;
}

struct Shared {
    /// The mixed stereo stream, pulled by the OpenSL callback thread.
    source: Mutex<MixerSource>,
    /// The buffer queue interface, as a usize for the callback.
    queue: AtomicUsize,
    buffers: Mutex<[Vec<i16>; BUFFER_COUNT]>,
    next: AtomicUsize,
}

/// A running OpenSL ES output. Dropping it stops and destroys the player and
/// engine; the mixer and its sinks belong to the caller as on desktop.
pub struct AudioOutput {
    mixer: Mixer,
    engine: SlObjectItf,
    output_mix: SlObjectItf,
    player: SlObjectItf,
    play: SlPlayItf,
    queue: SlAndroidSimpleBufferQueueItf,
    shared: Arc<Shared>,
}

// The OpenSL handles are only used on the creating thread and by OpenSL's
// callback thread while `shared` is alive; the mixer is thread-safe.
unsafe impl Send for AudioOutput {}

impl AudioOutput {
    pub fn mixer(&self) -> &Mixer {
        &self.mixer
    }

    pub fn format(&self) -> (u16, u32) {
        (CHANNELS, SAMPLE_RATE)
    }

    /// Pause or resume the OpenSL player for an Android background transition.
    pub fn set_suspended(&self, suspended: bool) {
        let state = if suspended {
            SL_PLAYSTATE_PAUSED
        } else {
            SL_PLAYSTATE_PLAYING
        };
        if !self.play.is_null() {
            let _ = unsafe { set_playing(self.play, state) };
        }
    }

    /// Build the engine, output mix and a 48 kHz stereo PCM player. `None` on
    /// any OpenSL failure, which leaves the game silent but running.
    pub fn open() -> Option<Self> {
        Self::open_unsafe()
    }

    fn open_unsafe() -> Option<Self> {
        unsafe {
        let mut engine: SlObjectItf = ptr::null();
        if slCreateEngine(
            &mut engine,
            0,
            ptr::null(),
            0,
            ptr::null(),
            ptr::null(),
        ) != SL_RESULT_SUCCESS
            || engine.is_null()
            || !realize(engine)
        {
            destroy(engine);
            return None;
        }

        let mut engine_itf: SlEngineItf = ptr::null();
        if !get_interface(engine, SL_IID_ENGINE, &mut engine_itf) {
            destroy(engine);
            return None;
        }
        let engine_vtable = *engine_itf;
        if engine_vtable.is_null() {
            destroy(engine);
            return None;
        }

        let mut output_mix: SlObjectItf = ptr::null();
        let Some(create_mix) = (*engine_vtable).create_output_mix else {
            destroy(engine);
            return None;
        };
        if create_mix(engine_itf, &mut output_mix, 0, ptr::null(), ptr::null())
            != SL_RESULT_SUCCESS
            || output_mix.is_null()
            || !realize(output_mix)
        {
            destroy(output_mix);
            destroy(engine);
            return None;
        }

        let mut locator = SlDataLocatorAndroidSimpleBufferQueue {
            locator_type: SL_DATALOCATOR_ANDROIDSIMPLEBUFFERQUEUE,
            num_buffers: BUFFER_COUNT as SlUint32,
        };
        let mut format = SlDataFormatPcm {
            format_type: SL_DATAFORMAT_PCM,
            num_channels: SlUint32::from(CHANNELS),
            samples_per_sec: SL_SAMPLINGRATE_48,
            bits_per_sample: SL_PCMSAMPLEFORMAT_FIXED_16,
            container_size: SL_PCMSAMPLEFORMAT_FIXED_16,
            channel_mask: SL_SPEAKER_FRONT_LEFT | SL_SPEAKER_FRONT_RIGHT,
            endianness: SL_BYTEORDER_LITTLEENDIAN,
        };
        let mut source = SlDataSource {
            locator: (&mut locator as *mut SlDataLocatorAndroidSimpleBufferQueue).cast(),
            format: (&mut format as *mut SlDataFormatPcm).cast(),
        };
        let mut mix_locator = SlDataLocatorOutputMix {
            locator_type: SL_DATALOCATOR_OUTPUTMIX,
            output_mix,
        };
        let mut sink = SlDataSink {
            locator: (&mut mix_locator as *mut SlDataLocatorOutputMix).cast(),
            format: ptr::null_mut(),
        };
        let ids = [SL_IID_ANDROIDSIMPLEBUFFERQUEUE];
        let required = [SL_BOOLEAN_TRUE];

        let Some(create_player) = (*engine_vtable).create_audio_player else {
            destroy(output_mix);
            destroy(engine);
            return None;
        };
        let mut player: SlObjectItf = ptr::null();
        if create_player(
            engine_itf,
            &mut player,
            &mut source,
            &mut sink,
            1,
            ids.as_ptr(),
            required.as_ptr(),
        ) != SL_RESULT_SUCCESS
            || player.is_null()
            || !realize(player)
        {
            destroy(player);
            destroy(output_mix);
            destroy(engine);
            return None;
        }

        let mut play: SlPlayItf = ptr::null();
        let mut queue: SlAndroidSimpleBufferQueueItf = ptr::null();
        if !get_interface(player, SL_IID_PLAY, &mut play)
            || !get_interface(player, SL_IID_ANDROIDSIMPLEBUFFERQUEUE, &mut queue)
        {
            destroy(player);
            destroy(output_mix);
            destroy(engine);
            return None;
        }

        let (mixer, source) = mixer(CHANNELS, SAMPLE_RATE);
        let shared = Arc::new(Shared {
            source: Mutex::new(source),
            queue: AtomicUsize::new(queue as usize),
            buffers: Mutex::new(std::array::from_fn(|_| {
                vec![0i16; BUFFER_FRAMES * usize::from(CHANNELS)]
            })),
            next: AtomicUsize::new(0),
        });

        let callback: SlBufferQueueCallback = Some(on_buffer_done);
        if !register_callback(queue, callback, Arc::as_ptr(&shared) as *mut c_void) {
            destroy(player);
            destroy(output_mix);
            destroy(engine);
            return None;
        }

        // Fill the queue before starting: every buffer is real audio, so there
        // is no initial silence, and the callback keeps rotating them.
        let queued = match (shared.source.lock(), shared.buffers.lock()) {
            (Ok(mut source), Ok(mut buffers)) => {
                let mut ok = true;
                for buffer in buffers.iter_mut() {
                    fill(&mut source, buffer);
                    if !enqueue(queue, buffer) {
                        ok = false;
                        break;
                    }
                }
                ok
            }
            _ => false,
        };
        if !queued || !set_playing(play, SL_PLAYSTATE_PLAYING) {
            destroy(player);
            destroy(output_mix);
            destroy(engine);
            return None;
        }

        Some(Self {
            mixer,
            engine,
            output_mix,
            player,
            play,
            queue,
            shared,
        })
        }
    }
}

impl Drop for AudioOutput {
    fn drop(&mut self) {
        unsafe {
            if !self.play.is_null() {
                set_playing(self.play, SL_PLAYSTATE_STOPPED);
            }
            if !self.queue.is_null() {
                let queue_vtable = *self.queue;
                if !queue_vtable.is_null()
                    && let Some(clear) = (*queue_vtable).clear
                {
                    clear(self.queue);
                }
            }
            destroy(self.player);
            destroy(self.output_mix);
            destroy(self.engine);
        }
        let _ = &self.shared;
    }
}

unsafe extern "C" fn on_buffer_done(
    _queue: SlAndroidSimpleBufferQueueItf,
    context: *mut c_void,
) {
    if context.is_null() {
        return;
    }
    let shared = unsafe { &*context.cast::<Shared>() };
    let Ok(mut source) = shared.source.lock() else {
        return;
    };
    let Ok(mut buffers) = shared.buffers.lock() else {
        return;
    };
    let index = shared.next.fetch_add(1, Ordering::Relaxed) % BUFFER_COUNT;
    let buffer = &mut buffers[index];
    fill(&mut source, buffer);
    let queue = shared.queue.load(Ordering::Relaxed) as SlAndroidSimpleBufferQueueItf;
    unsafe {
        let _ = enqueue(queue, buffer);
    }
}

fn fill(source: &mut MixerSource, buffer: &mut [i16]) {
    for sample in buffer.iter_mut() {
        let value = source.next().unwrap_or(0.0);
        *sample = (value.clamp(-1.0, 1.0) * 32767.0) as i16;
    }
}

/// The vtable of a non-null OpenSL object, or None when either pointer is null.
unsafe fn vtable<'a, T>(object: *const *const T) -> Option<&'a T> {
    if object.is_null() {
        return None;
    }
    let table = unsafe { *object };
    if table.is_null() {
        return None;
    }
    Some(unsafe { &*table })
}

unsafe fn realize(object: SlObjectItf) -> bool {
    unsafe {
        vtable(object)
            .and_then(|table| table.realize)
            .is_some_and(|realize| realize(object, SL_BOOLEAN_FALSE) == SL_RESULT_SUCCESS)
    }
}

unsafe fn get_interface<T>(object: SlObjectItf, id: SlInterfaceId, out: *mut T) -> bool {
    unsafe {
        vtable(object)
            .and_then(|table| table.get_interface)
            .is_some_and(|get_interface| get_interface(object, id, out.cast()) == SL_RESULT_SUCCESS)
    }
}

unsafe fn destroy(object: SlObjectItf) {
    if let Some(destroy) = unsafe { vtable(object).and_then(|table| table.destroy) } {
        unsafe { destroy(object) }
    }
}

unsafe fn register_callback(
    queue: SlAndroidSimpleBufferQueueItf,
    callback: SlBufferQueueCallback,
    context: *mut c_void,
) -> bool {
    unsafe {
        vtable(queue)
            .and_then(|table| table.register_callback)
            .is_some_and(|register| register(queue, callback, context) == SL_RESULT_SUCCESS)
    }
}

unsafe fn enqueue(queue: SlAndroidSimpleBufferQueueItf, buffer: &[i16]) -> bool {
    let bytes = (buffer.len() * std::mem::size_of::<i16>()) as SlUint32;
    unsafe {
        vtable(queue)
            .and_then(|table| table.enqueue)
            .is_some_and(|enqueue| enqueue(queue, buffer.as_ptr().cast(), bytes) == SL_RESULT_SUCCESS)
    }
}

unsafe fn set_playing(play: SlPlayItf, state: SlUint32) -> bool {
    unsafe {
        vtable(play)
            .and_then(|table| table.set_play_state)
            .is_some_and(|set_play_state| set_play_state(play, state) == SL_RESULT_SUCCESS)
    }
}
