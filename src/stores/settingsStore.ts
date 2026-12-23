import { create } from "zustand";
import { subscribeWithSelector } from "zustand/middleware";
import type {
  AppSettings as Settings,
  AudioDevice,
  FileBatchOptions,
  FileTextSave,
  LlmProvider,
  ModelTestLibrary,
  ProgressStyle,
  SidebarLayout,
} from "@/bindings";
import { commands } from "@/bindings";

interface SettingsStore {
  settings: Settings | null;
  defaultSettings: Settings | null;
  isLoading: boolean;
  isUpdating: Record<string, boolean>;
  audioDevices: AudioDevice[];
  outputDevices: AudioDevice[];
  customSounds: { start: boolean; stop: boolean };

  // Actions
  initialize: () => Promise<void>;
  loadDefaultSettings: () => Promise<void>;
  updateSetting: <K extends keyof Settings>(
    key: K,
    value: Settings[K],
  ) => Promise<void>;
  resetSetting: (key: keyof Settings) => Promise<void>;
  refreshSettings: () => Promise<void>;
  refreshAudioDevices: () => Promise<void>;
  refreshOutputDevices: () => Promise<void>;
  updateBinding: (id: string, binding: string) => Promise<void>;
  resetBinding: (id: string) => Promise<void>;
  getSetting: <K extends keyof Settings>(key: K) => Settings[K] | undefined;
  isUpdatingKey: (key: string) => boolean;
  playTestSound: (soundType: "start" | "stop") => Promise<void>;
  checkCustomSounds: () => Promise<void>;

  // Internal state setters
  setSettings: (settings: Settings | null) => void;
  setDefaultSettings: (defaultSettings: Settings | null) => void;
  setLoading: (loading: boolean) => void;
  setUpdating: (key: string, updating: boolean) => void;
  setAudioDevices: (devices: AudioDevice[]) => void;
  setOutputDevices: (devices: AudioDevice[]) => void;
  setCustomSounds: (sounds: { start: boolean; stop: boolean }) => void;
}

// Note: Default settings are now fetched from Rust via commands.getDefaultSettings()
// This ensures platform-specific defaults (like overlay_position, shortcuts, paste_method) work correctly

const DEFAULT_AUDIO_DEVICE: AudioDevice = {
  index: "default",
  name: "Default",
  is_default: true,
};

/**
 * Sidebar layout writes, one after another: each is the whole layout, so an
 * older one must never land after a newer one.
 */
let layoutWrites: Promise<unknown> = Promise.resolve();
/** Writes queued and not done yet; a failed one re-reads only after the last. */
let layoutPending = 0;
let layoutFailed = false;

const settingUpdaters: {
  [K in keyof Settings]?: (value: Settings[K]) => Promise<unknown>;
} = {
  always_on_microphone: (value) =>
    commands.updateMicrophoneMode(value as boolean),
  mic_keep_warm_minutes: (value) =>
    commands.changeMicKeepWarmSetting(value as number),
  pause_button_enabled: (value) =>
    commands.changePauseButtonSetting(value as boolean),
  mic_warmup_wait: (value) =>
    commands.changeMicWarmupWaitSetting(value as boolean),
  too_quiet_hint: (value) =>
    commands.changeTooQuietHintSetting(value as boolean),
  too_quiet_hint_box: (value) =>
    commands.changeTooQuietHintBoxSetting(value as boolean),
  undo_word_enabled: (value) =>
    commands.changeUndoWordSetting(value as boolean),
  live_text_box_enabled: (value) =>
    commands.changeLiveTextBoxSetting(value as boolean),
  live_text_mode: (value) =>
    commands.changeLiveTextModeSetting(value as "last_words" | "full_text"),
  live_text_fade: (value) =>
    commands.changeLiveTextFadeSetting(value as boolean),
  live_text_after_stop: (value) =>
    commands.changeLiveTextAfterStopSetting(value as boolean),
  live_text_font_size: (value) =>
    commands.changeLiveTextFontSizeSetting(value as number),
  pill_scale: (value) => commands.changePillScaleSetting(value as number),
  live_text_lines: (value) =>
    commands.changeLiveTextLinesSetting(value as number),
  reopen_last_page: (value) =>
    commands.changeReopenLastPageSetting(value as boolean),
  progress_style: (value) =>
    commands.changeProgressStyleSetting(value as ProgressStyle),
  progress_glow: (value) => commands.changeProgressGlowSetting(value as number),
  progress_line_glow: (value) =>
    commands.changeProgressLineGlowSetting(value as boolean),
  sound_bars_wide: (value) =>
    commands.changeSoundBarsWideSetting(value as boolean),
  progress_color: (value) =>
    commands.changeProgressColorSetting(value as string),
  live_text_width: (value) =>
    commands.changeLiveTextWidthSetting(value as number),
  altgr_warning_enabled: (value) =>
    commands.changeAltgrWarningSetting(value as boolean),
  remote_keys_enabled: (value) =>
    commands.changeRemoteKeysSetting(value as boolean),
  remote_keys_cjk_input: (value) =>
    commands.changeRemoteKeysCjkInputSetting(value as boolean),
  audio_feedback: (value) =>
    commands.changeAudioFeedbackSetting(value as boolean),
  audio_feedback_volume: (value) =>
    commands.changeAudioFeedbackVolumeSetting(value as number),
  sound_theme: (value) => commands.changeSoundThemeSetting(value as string),
  start_hidden: (value) => commands.changeStartHiddenSetting(value as boolean),
  autostart_enabled: async (value) => {
    const result = await commands.changeAutostartSetting(value as boolean);
    if (result.status === "error") throw new Error(result.error);
  },
  portable_autostart_consent: async (value) => {
    const result = await commands.changePortableAutostartConsentSetting(
      value as "never_asked" | "granted" | "declined",
    );
    if (result.status === "error") throw new Error(result.error);
  },
  automatic_update_checks: async (value) => {
    const result = await commands.changeAutomaticUpdateChecksSetting(
      value as boolean,
    );
    if (result.status === "error") throw new Error(result.error);
  },
  automatic_silent_updates: async (value) => {
    const result = await commands.changeAutomaticSilentUpdatesSetting(
      value as boolean,
    );
    if (result.status === "error") throw new Error(result.error);
  },
  silent_update_time_local: async (value) => {
    const result = await commands.changeSilentUpdateTimeLocalSetting(
      value as string,
    );
    if (result.status === "error") throw new Error(result.error);
  },
  silent_update_jitter_minutes: async (value) => {
    const result = await commands.changeSilentUpdateJitterMinutesSetting(
      value as number,
    );
    if (result.status === "error") throw new Error(result.error);
  },
  push_to_talk: (value) => commands.changePttSetting(value as boolean),
  typing_start_delay_secs: (value) =>
    commands.changeTypingStartDelaySetting(value as number),
  typing_key_delay_ms: (value) =>
    commands.changeTypingKeyDelaySetting(value as number),
  llm_providers: (value) => commands.updateLlmProviders(value as LlmProvider[]),
  model_test_library: (value) =>
    commands.updateModelTestLibrary(value as ModelTestLibrary),
  post_process_provider_ref: (value) =>
    commands.setPostProcessProviderRef(value as string),
  post_process_temperature: (value) =>
    commands.changePostProcessTemperatureSetting(value as number),
  selected_microphone: (value) =>
    commands.setSelectedMicrophone(
      (value as string) === "Default" || value === null
        ? "default"
        : (value as string),
    ),
  clamshell_microphone: (value) =>
    commands.setClamshellMicrophone(
      (value as string) === "Default" ? "default" : (value as string),
    ),
  selected_output_device: (value) =>
    commands.setSelectedOutputDevice(
      (value as string) === "Default" || value === null
        ? "default"
        : (value as string),
    ),
  recording_retention_period: (value) =>
    commands.updateRecordingRetentionPeriod(value as string),
  translate_to_english: (value) =>
    commands.changeTranslateToEnglishSetting(value as boolean),
  selected_language: (value) =>
    commands.changeSelectedLanguageSetting(value as string),
  overlay_position: (value) =>
    commands.changeOverlayPositionSetting(value as string),
  app_theme: (value) => commands.changeAppThemeSetting(value as string),
  debug_mode: (value) => commands.changeDebugModeSetting(value as boolean),
  custom_words: (value) => commands.updateCustomWords(value as string[]),
  word_correction_threshold: (value) =>
    commands.changeWordCorrectionThresholdSetting(value as number),
  paste_method: (value) => commands.changePasteMethodSetting(value as string),
  paste_method_ptt: (value) =>
    commands.changePasteMethodPttSetting(value as string),
  typing_tool: (value) => commands.changeTypingToolSetting(value as string),
  external_script_path: (value) =>
    commands.changeExternalScriptPathSetting(value as string | null),
  clipboard_handling: (value) =>
    commands.changeClipboardHandlingSetting(value as string),
  paste_last_paste_method: (value) =>
    commands.changePasteLastPasteMethodSetting(value as string),
  paste_last_clipboard_handling: (value) =>
    commands.changePasteLastClipboardHandlingSetting(value as string),
  auto_submit: (value) => commands.changeAutoSubmitSetting(value as boolean),
  auto_submit_key: (value) =>
    commands.changeAutoSubmitKeySetting(value as string),
  submit_paste_method: (value) =>
    commands.changeSubmitPasteMethodSetting(value as string),
  submit_key: (value) => commands.changeSubmitKeySetting(value as string),
  submit_idle_behavior: (value) =>
    commands.changeSubmitIdleBehaviorSetting(value as string),
  submit_clipboard_handling: (value) =>
    commands.changeSubmitClipboardHandlingSetting(value as string),
  clipboard_restore_delay: (value) =>
    commands.changeClipboardRestoreDelaySetting(value as string),
  clipboard_restore_delay_remote: (value) =>
    commands.changeClipboardRestoreDelayRemoteSetting(
      (value as string | null) ?? "",
    ),
  submit_clipboard_restore_delay: (value) =>
    commands.changeSubmitClipboardRestoreDelaySetting(value as string),
  jumper_submit_delay: (value) =>
    commands.changeJumperSubmitDelaySetting(value as string),
  jumper_paste_delay: (value) =>
    commands.changeJumperPasteDelaySetting(value as string),
  jumper_submit_delay_remote: (value) =>
    commands.changeJumperSubmitDelayRemoteSetting(value as string),
  jumper_paste_delay_remote: (value) =>
    commands.changeJumperPasteDelayRemoteSetting(value as string),
  jumper_remote_match_strings: (value) =>
    commands.setJumperRemoteMatchStrings(value as string[]),
  return_focus_output: (value) =>
    commands.changeReturnFocusSetting("output", value as boolean),
  return_focus_submit: (value) =>
    commands.changeReturnFocusSetting("submit", value as boolean),
  anchor_action_output_idle: (value) =>
    commands.changeAnchorActionSetting("output_idle", value as string),
  anchor_action_output_stop: (value) =>
    commands.changeAnchorActionSetting("output_stop", value as string),
  anchor_action_submit_idle: (value) =>
    commands.changeAnchorActionSetting("submit_idle", value as string),
  anchor_action_submit_stop: (value) =>
    commands.changeAnchorActionSetting("submit_stop", value as string),
  anchor_action_output_idle_slot: (value) =>
    commands.changeAnchorActionSlotSetting("output_idle", value as number),
  anchor_action_output_stop_slot: (value) =>
    commands.changeAnchorActionSlotSetting("output_stop", value as number),
  anchor_action_submit_idle_slot: (value) =>
    commands.changeAnchorActionSlotSetting("submit_idle", value as number),
  anchor_action_submit_stop_slot: (value) =>
    commands.changeAnchorActionSlotSetting("submit_stop", value as number),
  // jumper_track_enabled / jumper_track_slot are deprecated (superseded by
  // the per-flow fields below) and have no updater: the backend commands now
  // require a `flow` arg, so there's nothing left to route these to.
  jumper_track_output_enabled: (value) =>
    commands.changeJumperTrackSetting("output", value as boolean),
  jumper_track_output_slot: (value) =>
    commands.changeJumperTrackSlotSetting("output", value as number),
  jumper_track_submit_enabled: (value) =>
    commands.changeJumperTrackSetting("submit", value as boolean),
  jumper_track_submit_slot: (value) =>
    commands.changeJumperTrackSlotSetting("submit", value as number),
  // jumper_save_cursor_slots (Vec<bool>), jumper_cursor_mode_slots
  // (Vec<CursorMode>) and anchor_on_finish_require_same_flow are driven by
  // direct command calls from JumperSettings (commands.changeJumperSaveCursorSlot
  // / changeJumperCursorModeSlot / changeAnchorRequireSameFlow), so they have no
  // updater entries here.
  translator_model_unload_timeout: (value) =>
    commands.changeTranslatorModelUnloadTimeout(value as string),
  translator_model_unload_custom_seconds: (value) =>
    commands.changeTranslatorModelUnloadCustomSeconds(value as number),
  translator_enabled: (value) =>
    commands.changeTranslatorEnabled(value as boolean),
  translator_priority: (value) =>
    commands.changeTranslatorPriority(value as string),
  translator_model: (value) => commands.changeTranslatorModel(value as string),
  file_text_save: (value) =>
    commands.changeFileTextSaveSetting(value as FileTextSave),
  file_model: (value) => commands.changeFileModelSetting(value as string),
  file_keep_audio: (value) =>
    commands.changeFileKeepAudioSetting(value as boolean),
  files_folder: (value) => commands.changeFilesFolderSetting(value as string),
  file_batch: (value) =>
    commands.changeFileBatchOptionsSetting(value as FileBatchOptions),
  // A failed write does not throw (updateSetting would roll back to an older
  // whole layout, wiping later edits): the saved layout is read back instead.
  sidebar_layout: (value) => {
    layoutPending += 1;
    layoutWrites = layoutWrites
      .then(() => commands.changeSidebarLayoutSetting(value as SidebarLayout))
      .then((result) => {
        if (result.status === "error") throw new Error(result.error);
      })
      .catch((error) => {
        console.error("Failed to save the sidebar layout:", error);
        layoutFailed = true;
      })
      .finally(() => {
        layoutPending -= 1;
        // Read back what was saved only once no later edit is still on its
        // way, so a refresh never replaces an edit about to be written.
        if (layoutPending === 0 && layoutFailed) {
          layoutFailed = false;
          void commands.getAppSettings().then((saved) => {
            // An edit made while this read was out wins: it is on its way.
            if (saved.status !== "ok" || layoutPending > 0) return;
            useSettingsStore.setState((state) => ({
              settings: state.settings
                ? {
                    ...state.settings,
                    sidebar_layout: saved.data.sidebar_layout,
                  }
                : state.settings,
            }));
          });
        }
      });
    return layoutWrites;
  },
  proxy_mode: (value) => commands.changeProxyModeSetting(value as string),
  proxy_host: (value) => commands.changeProxyHostSetting(value as string),
  proxy_port: (value) => commands.changeProxyPortSetting(value as number),
  proxy_bypass: (value) => commands.changeProxyBypassSetting(value as string),
  proxy_auth: (value) => commands.changeProxyAuthSetting(value as string),
  proxy_username: (value) =>
    commands.changeProxyUsernameSetting(value as string),
  // proxy_password is set by commands.setProxyPassword from ProxySettings (it
  // is stored encrypted, so the plain text never goes through the store).
  jumper_persist: (value) =>
    commands.changeJumperPersistSetting(value as boolean),
  model_unload_custom_seconds: (value) =>
    commands.setModelUnloadCustomSeconds(value as number),
  history_limit: (value) => commands.updateHistoryLimit(value as number),
  post_process_enabled: (value) =>
    commands.changePostProcessEnabledSetting(value as boolean),
  post_process_selected_prompt_id: (value) =>
    commands.setPostProcessSelectedPrompt(value as string),
  mute_while_recording: (value) =>
    commands.changeMuteWhileRecordingSetting(value as boolean),
  pause_music_while_recording: (value) =>
    commands.changePauseMusicWhileRecordingSetting(value as boolean),
  // A failed write puts the switch back: with these, what the user sees must be
  // what is stored. (video_capture_ffmpeg_path is set by
  // commands.setVideoCaptureFfmpegPath, which also tests the file.)
  video_capture_enabled: async (value) => {
    const result = await commands.changeVideoCaptureEnabledSetting(
      value as boolean,
    );
    if (result.status === "error") throw new Error(result.error);
  },
  video_capture_auto_stills: async (value) => {
    const result = await commands.changeVideoCaptureAutoStillsSetting(
      value as boolean,
    );
    if (result.status === "error") throw new Error(result.error);
  },
  video_capture_record_video: async (value) => {
    const result = await commands.changeVideoCaptureRecordVideoSetting(
      value as boolean,
    );
    if (result.status === "error") throw new Error(result.error);
  },
  video_capture_fps: async (value) => {
    const result = await commands.changeVideoCaptureFpsSetting(value as number);
    if (result.status === "error") throw new Error(result.error);
  },
  video_capture_describe_provider: async (value) => {
    const result = await commands.changeVideoCaptureDescribeProviderSetting(
      value ?? "",
    );
    if (result.status === "error") throw new Error(result.error);
  },
  append_trailing_space: (value) =>
    commands.changeAppendTrailingSpaceSetting(value as boolean),
  preserve_transcriptions: (value) =>
    commands.changePreserveTranscriptionsSetting(value as boolean),
  recording_text_file: (value) =>
    commands.changeRecordingTextFileSetting(value as boolean),
  stt_server_url: (value) =>
    commands.changeSttServerSetting("stt_server_url", String(value)),
  stt_server_key: (value) =>
    commands.changeSttServerSetting("stt_server_key", String(value)),
  stt_server_model: (value) =>
    commands.changeSttServerSetting("stt_server_model", String(value)),
  stt_server_speakers: (value) =>
    commands.changeSttServerSetting("stt_server_speakers", String(value)),
  stt_server_speakers_model: (value) =>
    commands.changeSttServerSetting("stt_server_speakers_model", String(value)),
  stt_server_paste: (value) =>
    commands.changeSttServerSetting("stt_server_paste", String(value)),
  stt_text_prefix_enabled: (value) =>
    commands.changeSttServerSetting("stt_text_prefix_enabled", String(value)),
  stt_text_prefix_text: (value) =>
    commands.changeSttServerSetting("stt_text_prefix_text", String(value)),
  stt_text_prefix_newline: (value) =>
    commands.changeSttServerSetting("stt_text_prefix_newline", String(value)),
  stt_text_suffix_enabled: (value) =>
    commands.changeSttServerSetting("stt_text_suffix_enabled", String(value)),
  stt_text_suffix_text: (value) =>
    commands.changeSttServerSetting("stt_text_suffix_text", String(value)),
  stt_text_suffix_newline: (value) =>
    commands.changeSttServerSetting("stt_text_suffix_newline", String(value)),
  stt_speakers_prefix_enabled: (value) =>
    commands.changeSttServerSetting(
      "stt_speakers_prefix_enabled",
      String(value),
    ),
  stt_speakers_prefix_text: (value) =>
    commands.changeSttServerSetting("stt_speakers_prefix_text", String(value)),
  stt_speakers_prefix_newline: (value) =>
    commands.changeSttServerSetting(
      "stt_speakers_prefix_newline",
      String(value),
    ),
  stt_speakers_suffix_enabled: (value) =>
    commands.changeSttServerSetting(
      "stt_speakers_suffix_enabled",
      String(value),
    ),
  stt_speakers_suffix_text: (value) =>
    commands.changeSttServerSetting("stt_speakers_suffix_text", String(value)),
  stt_speakers_suffix_newline: (value) =>
    commands.changeSttServerSetting(
      "stt_speakers_suffix_newline",
      String(value),
    ),
  combine_keep_take_affixes: (value) =>
    commands.changeCombineSetting("combine_keep_take_affixes", String(value)),
  speakers_source: (value) =>
    commands.changeSpeakersSetting("speakers_source", String(value)),
  local_speakers_after_take: (value) =>
    commands.changeSpeakersSetting("local_speakers_after_take", String(value)),
  local_speakers_paste: (value) =>
    commands.changeSpeakersSetting("local_speakers_paste", String(value)),
  combine_separator: (value) =>
    commands.changeCombineSetting("combine_separator", String(value)),
  combine_prefix_enabled: (value) =>
    commands.changeCombineSetting("combine_prefix_enabled", String(value)),
  combine_prefix_text: (value) =>
    commands.changeCombineSetting("combine_prefix_text", String(value)),
  combine_prefix_newline: (value) =>
    commands.changeCombineSetting("combine_prefix_newline", String(value)),
  combine_suffix_enabled: (value) =>
    commands.changeCombineSetting("combine_suffix_enabled", String(value)),
  combine_suffix_text: (value) =>
    commands.changeCombineSetting("combine_suffix_text", String(value)),
  combine_suffix_newline: (value) =>
    commands.changeCombineSetting("combine_suffix_newline", String(value)),
  transcription_fallbacks: (value) =>
    commands.changeTranscriptionFallbacksSetting(value as string[]),
  capture_source: (value) =>
    commands.changeCaptureSourceSetting(value as string),
  system_audio_device: (value) =>
    commands.changeSystemAudioDeviceSetting(
      value === null || value === "default" ? "default" : (value as string),
    ),
  system_audio_gain: (value) =>
    commands.changeSystemAudioGainSetting(value as number),
  system_audio_delay_ms: (value) =>
    commands.changeSystemAudioDelayMsSetting(value as number),
  output_prefix_enabled: (value) =>
    commands.changeOutputPrefixEnabledSetting(value as boolean),
  output_prefix_text: (value) =>
    commands.changeOutputPrefixTextSetting(value as string),
  output_prefix_newline: (value) =>
    commands.changeOutputPrefixNewlineSetting(value as boolean),
  output_suffix_enabled: (value) =>
    commands.changeOutputSuffixEnabledSetting(value as boolean),
  output_suffix_text: (value) =>
    commands.changeOutputSuffixTextSetting(value as string),
  output_suffix_newline: (value) =>
    commands.changeOutputSuffixNewlineSetting(value as boolean),
  submit_prefix_enabled: (value) =>
    commands.changeSubmitPrefixEnabledSetting(value as boolean),
  submit_prefix_text: (value) =>
    commands.changeSubmitPrefixTextSetting(value as string),
  submit_prefix_newline: (value) =>
    commands.changeSubmitPrefixNewlineSetting(value as boolean),
  submit_suffix_enabled: (value) =>
    commands.changeSubmitSuffixEnabledSetting(value as boolean),
  submit_suffix_text: (value) =>
    commands.changeSubmitSuffixTextSetting(value as string),
  submit_suffix_newline: (value) =>
    commands.changeSubmitSuffixNewlineSetting(value as boolean),
  typing_chunk_chars: (value) =>
    commands.changeTypingChunkCharsSetting(value as number),
  typing_chunk_delay_ms: (value) =>
    commands.changeTypingChunkDelaySetting(value as number),
  crash_resilient_recording: (value) =>
    commands.changeCrashResilientRecordingSetting(value as boolean),
  log_level: (value) => commands.setLogLevel(value as any),
  app_language: (value) => commands.changeAppLanguageSetting(value as string),
  cancel_behavior: (value) =>
    commands.changeCancelBehaviorSetting(value as string),
  transcription_mode: (value) =>
    commands.changeTranscriptionModeSetting(value as string),
  transcription_mode_ptt: (value) =>
    commands.changeTranscriptionModePttSetting(value as string),
  transcribe_gpu_device: (value) =>
    commands.changeTranscribeGpuDeviceSetting(value as number),
  api_transcription_url: (value) =>
    commands.changeApiTranscriptionUrlSetting(value as string),
  api_transcription_key: (value) =>
    commands.changeApiTranscriptionKeySetting(value as string),
  nvidia_transcription_key: (value) =>
    commands.changeNvidiaTranscriptionKeySetting(value as string),
  nvidia_transcription_function_id: (value) =>
    commands.changeNvidiaTranscriptionFunctionIdSetting(value as string),
  api_transcription_model: (value) =>
    commands.changeApiTranscriptionModelSetting(value as string),
  openrouter_transcription_url: (value) =>
    commands.changeOpenrouterTranscriptionUrlSetting(value as string),
  openrouter_transcription_key: (value) =>
    commands.changeOpenrouterTranscriptionKeySetting(value as string),
  openrouter_transcription_model: (value) =>
    commands.changeOpenrouterTranscriptionModelSetting(value as string),
  openrouter_transcription_route: (value) =>
    commands.changeOpenrouterTranscriptionRouteSetting(value as string),
  openrouter_transcription_audio_format: (value) =>
    commands.changeOpenrouterTranscriptionAudioFormatSetting(value as string),
  show_tray_icon: (value) =>
    commands.changeShowTrayIconSetting(value as boolean),
  post_process_disable_thinking: (value) =>
    commands.changePostProcessDisableThinkingSetting(value as boolean),
};

export const useSettingsStore = create<SettingsStore>()(
  subscribeWithSelector((set, get) => ({
    settings: null,
    defaultSettings: null,
    isLoading: true,
    isUpdating: {},
    audioDevices: [],
    outputDevices: [],
    customSounds: { start: false, stop: false },

    // Internal setters
    setSettings: (settings) => set({ settings }),
    setDefaultSettings: (defaultSettings) => set({ defaultSettings }),
    setLoading: (isLoading) => set({ isLoading }),
    setUpdating: (key, updating) =>
      set((state) => ({
        isUpdating: { ...state.isUpdating, [key]: updating },
      })),
    setAudioDevices: (audioDevices) => set({ audioDevices }),
    setOutputDevices: (outputDevices) => set({ outputDevices }),
    setCustomSounds: (customSounds) => set({ customSounds }),

    // Getters
    getSetting: (key) => get().settings?.[key],
    isUpdatingKey: (key) => get().isUpdating[key] || false,

    // Load settings from store
    refreshSettings: async () => {
      try {
        const result = await commands.getAppSettings();
        if (result.status === "ok") {
          const settings = result.data;
          const normalizedSettings: Settings = {
            ...settings,
            always_on_microphone: settings.always_on_microphone ?? false,
            selected_microphone: settings.selected_microphone ?? "Default",
            clamshell_microphone: settings.clamshell_microphone ?? "Default",
            selected_output_device:
              settings.selected_output_device ?? "Default",
          };
          set({ settings: normalizedSettings, isLoading: false });
        } else {
          console.error("Failed to load settings:", result.error);
          set({ isLoading: false });
        }
      } catch (error) {
        console.error("Failed to load settings:", error);
        set({ isLoading: false });
      }
    },

    // Load audio devices
    refreshAudioDevices: async () => {
      try {
        const result = await commands.getAvailableMicrophones();
        if (result.status === "ok") {
          const devicesWithDefault = [
            DEFAULT_AUDIO_DEVICE,
            ...result.data.filter(
              (d) => d.name !== "Default" && d.name !== "default",
            ),
          ];
          set({ audioDevices: devicesWithDefault });
        } else {
          set({ audioDevices: [DEFAULT_AUDIO_DEVICE] });
        }
      } catch (error) {
        console.error("Failed to load audio devices:", error);
        set({ audioDevices: [DEFAULT_AUDIO_DEVICE] });
      }
    },

    // Load output devices
    refreshOutputDevices: async () => {
      try {
        const result = await commands.getAvailableOutputDevices();
        if (result.status === "ok") {
          const devicesWithDefault = [
            DEFAULT_AUDIO_DEVICE,
            ...result.data.filter(
              (d) => d.name !== "Default" && d.name !== "default",
            ),
          ];
          set({ outputDevices: devicesWithDefault });
        } else {
          set({ outputDevices: [DEFAULT_AUDIO_DEVICE] });
        }
      } catch (error) {
        console.error("Failed to load output devices:", error);
        set({ outputDevices: [DEFAULT_AUDIO_DEVICE] });
      }
    },

    // Play a test sound
    playTestSound: async (soundType: "start" | "stop") => {
      try {
        await commands.playTestSound(soundType);
      } catch (error) {
        console.error(`Failed to play test sound (${soundType}):`, error);
      }
    },

    checkCustomSounds: async () => {
      try {
        const sounds = await commands.checkCustomSounds();
        get().setCustomSounds(sounds);
      } catch (error) {
        console.error("Failed to check custom sounds:", error);
      }
    },

    // Update a specific setting
    updateSetting: async <K extends keyof Settings>(
      key: K,
      value: Settings[K],
    ) => {
      const { settings, setUpdating } = get();
      const updateKey = String(key);
      const originalValue = settings?.[key];

      setUpdating(updateKey, true);

      try {
        set((state) => ({
          settings: state.settings ? { ...state.settings, [key]: value } : null,
        }));

        const updater = settingUpdaters[key];
        if (updater) {
          await updater(value);
        } else if (key !== "bindings" && key !== "selected_model") {
          console.warn(`No handler for setting: ${String(key)}`);
        }
      } catch (error) {
        console.error(`Failed to update setting ${String(key)}:`, error);
        if (settings) {
          set({ settings: { ...settings, [key]: originalValue } });
        }
      } finally {
        setUpdating(updateKey, false);
      }
    },

    // Reset a setting to its default value
    resetSetting: async (key) => {
      const { defaultSettings } = get();
      if (defaultSettings) {
        const defaultValue = defaultSettings[key];
        if (defaultValue !== undefined) {
          await get().updateSetting(key, defaultValue as any);
        }
      }
    },

    // Update a specific binding
    updateBinding: async (id, binding) => {
      const { settings, setUpdating } = get();
      const updateKey = `binding_${id}`;
      const originalBinding = settings?.bindings?.[id]?.current_binding;

      setUpdating(updateKey, true);

      try {
        // Optimistic update
        set((state) => ({
          settings: state.settings
            ? {
                ...state.settings,
                bindings: {
                  ...state.settings.bindings,
                  [id]: {
                    ...state.settings.bindings[id]!,
                    current_binding: binding,
                  },
                },
              }
            : null,
        }));

        const result = await commands.changeBinding(id, binding);

        // Check if the command executed successfully
        if (result.status === "error") {
          throw new Error(result.error);
        }

        // Check if the binding change was successful
        if (!result.data.success) {
          throw new Error(result.data.error || "Failed to update binding");
        }
      } catch (error) {
        console.error(`Failed to update binding ${id}:`, error);

        // Rollback on error ("" is a real value: the shortcut was set to None)
        if (originalBinding !== undefined && get().settings) {
          set((state) => ({
            settings: state.settings
              ? {
                  ...state.settings,
                  bindings: {
                    ...state.settings.bindings,
                    [id]: {
                      ...state.settings.bindings[id]!,
                      current_binding: originalBinding,
                    },
                  },
                }
              : null,
          }));
        }

        // Re-throw to let the caller know it failed
        throw error;
      } finally {
        setUpdating(updateKey, false);
      }
    },

    // Reset a specific binding
    resetBinding: async (id) => {
      const { setUpdating, refreshSettings } = get();
      const updateKey = `binding_${id}`;

      setUpdating(updateKey, true);

      try {
        await commands.resetBinding(id);
        await refreshSettings();
      } catch (error) {
        console.error(`Failed to reset binding ${id}:`, error);
      } finally {
        setUpdating(updateKey, false);
      }
    },

    // Load default settings from Rust
    loadDefaultSettings: async () => {
      try {
        const result = await commands.getDefaultSettings();
        if (result.status === "ok") {
          set({ defaultSettings: result.data });
        } else {
          console.error("Failed to load default settings:", result.error);
        }
      } catch (error) {
        console.error("Failed to load default settings:", error);
      }
    },

    // Initialize everything
    initialize: async () => {
      const { refreshSettings, checkCustomSounds, loadDefaultSettings } = get();

      // Note: Audio devices are NOT refreshed here. The frontend (App.tsx)
      // is responsible for calling refreshAudioDevices/refreshOutputDevices
      // after onboarding completes. This avoids triggering permission dialogs
      // on macOS before the user is ready.
      await Promise.all([
        loadDefaultSettings(),
        refreshSettings(),
        checkCustomSounds(),
      ]);
    },
  })),
);
