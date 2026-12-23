//! The primitives, each drawn from the tokens alone, after sokkel-ui's components of the same name.

mod activity;
mod agenda;
mod alert_ticker;
mod api_link;
mod arrange;
mod asset_grid;
mod board;
mod board_item_panel;
mod button;
mod calendar;
mod call_bar;
mod call_stage;
mod call_tile;
mod camera_control;
mod camera_wall;
mod carry;
mod chat;
mod chip;
mod chip_bar;
mod choice;
mod clip_timeline;
mod code_editor;
mod code_readout;
mod color_field;
mod commands;
mod comment_thread;
mod component_section;
mod consequences;
mod contents;
mod countdown;
mod dashboard;
mod dashboard_row;
mod datetime;
mod departure_board;
mod detail_pane;
mod detection_gallery;
mod detection_overlay;
mod detection_timeline;
mod diff_view;
mod display;
mod document_tabs;
mod dot;
mod download_button;
mod edit_preview;
mod emoji_picker;
mod empty;
mod entry;
mod fields;
mod file_field;
mod file_preview;
mod filter_chip;
mod filters;
mod form_fields;
mod frame;
mod freshness;
mod info;
mod inline_code;
mod inline_edit;
mod item;
mod item_card;
mod json_schema;
mod json_tree;
mod kiosk;
mod layout;
mod letter;
mod line_badge;
mod list_row;
mod log_view;
mod markdown;
mod media_controls;
mod media_slider;
mod menu;
mod message_composer;
mod meta_line;
mod meter;
mod mini_month;
mod money;
mod not_found;
mod notification_inbox;
mod number_field;
mod one_time_code_field;
mod overlay;
mod page;
mod pane_header;
mod pane_tabs;
mod panel_menu;
mod panel_state;
mod panes;
mod period_picker;
mod person;
mod phone_number;
mod picture_zones;
mod playback_timeline;
mod problem;
mod progress;
mod prompt;
mod property_row;
mod range_select;
mod rating;
mod reaction_bar;
mod reference_field;
mod repeat_field;
mod run_timeline;
pub(crate) mod scrub;
pub use scrub::{SCRUB_SLOP, ScrubRange, scrub_by, scrubbed};
pub(crate) mod schema_form;
mod search;
mod search_results;
mod secret_field;
mod section;
mod series_scope_dialog;
mod server_menu;
mod service_notice;
mod settings;
mod sheet;
mod shortcuts;
mod show_more;
mod sign_in;
mod sign_in_art;
mod slider_field;
/// The visualizer's levels, shapes and constants, after sokkel-ui's `sound.ts`, for an app that
/// feeds it live data; kept under their module so their plain names stay out of the crate root.
pub mod sound_visualizer;
mod speak_button;
mod star_button;
mod stat;
mod stat_panel;
mod status_wall;
mod swatch_picker;
mod switch;
mod table;
mod table_edit;
mod tags_field;
mod task_card;
mod text_field;
mod threshold_legend;
mod time;
mod time_axis;
mod time_field;
mod time_range;
mod toast;
mod tour;
mod track_card;
mod track_glyph;
mod track_roster;
mod tree;
mod tree_select;
mod uptime;
mod variables;
mod vector_field;
mod video_follow;
mod video_player;
mod waveform;
mod week;
mod windowed_pane;

pub use activity::{ActivityItem, ActivityList, ActivityResponse, ActivityTone, ActivityWords, BarList, BarListItem};
pub use agenda::{Agenda, AgendaResponse, AgendaWords, CalendarViewWords, DayAgenda, EmptyDays, events_on};
pub use alert_ticker::{
    AlertTicker, AlertTickerItem, AlertTickerResponse, AlertTickerWords, AlertTone, alert_ticker_next,
    alert_ticker_shown,
};
pub use api_link::{ApiLink, ApiLinkWords};
pub use arrange::{
    ALL_SPANS, ArrangeItem, DashboardArrange, DashboardArrangeResponse, DashboardArrangeWords, DashboardEdit,
    DashboardEditActions, DashboardEditOutcome, DashboardEditWords, DashboardLayoutItem, DashboardWidget,
    arranged_index, move_item, panel_tools,
};
pub use asset_grid::{
    ASSET_DRAG_KIND, ASSET_TILE_SIZE, AssetGrid, AssetGridResponse, AssetGridState, AssetGridWords, AssetItem,
    AssetKindWords, AssetTile, AssetView, asset_drag_data, grid_step,
};
pub use board::{
    BOARD_COLUMN, Board, BoardAlign, BoardCard, BoardCardWords, BoardColumn, BoardColumnWords, BoardHead, BoardLabel,
    BoardLane, BoardLaneWords, BoardMove, BoardResponse, BoardZone, CardResponse, LaneResponse,
};
pub use board_item_panel::{
    BoardChecklist, BoardChecklistWords, BoardItemPanel, BoardItemPanelResponse, BoardItemPanelWords, ChecklistChange,
    ChecklistStep, SayCount,
};
pub use button::{Button, ButtonSize, ButtonVariant, GroupPlace, IconButton};
pub use calendar::{Calendar, CalendarWords, RangeCalendar, WeekStart, calendar_forget, range_day_shut};
pub use call_bar::{
    CALL_BAR_MID_ROOM, CALL_BAR_NARROW_ROOM, CALL_BAR_SHORTCUTS, CallBar, CallBarItem, CallBarMenu, CallBarPlacement,
    CallBarResponse, CallBarShortcuts, CallBarWords, CallDevice, CallDeviceList, call_bar_keys,
};
pub use call_stage::{CALL_STAGE_COLUMN, CallStage, CallStageWords, call_stage_columns};
pub use call_tile::{CallTile, CallTileWords, call_tile_height, call_tile_picture};
pub use camera_control::{CameraControl, CameraControlResponse, CameraControlWords, CameraMove, CameraPreset};
pub use camera_wall::{
    Camera, CameraFact, CameraState, CameraWall, CameraWallMin, CameraWallResponse, CameraWallWords,
};
pub use carry::{CarryAt, carried, carried_from, carry_cancel, carry_pick_up, carry_steer, carry_target};
pub use chat::{
    AnswerColumn, AnswerColumnResponse, AnswerColumnWords, AnswerState, AssistantReply, AssistantReplyResponse,
    AssistantReplyWords, AssistantState, AttachmentKind, Bubble, BubbleVariant, Composer, ComposerAttachment,
    ComposerContext, ComposerDictationWords, ComposerLayout, ComposerResponse, ComposerWords, Conversation,
    ConversationEntry, ConversationGroup, ConversationHistory, ConversationHistoryResponse, ConversationHistoryWords,
    Dictation, DictationAsk, DictationProblem, MentionWords, ReactionChips, ReactionChipsWords, ReplyFeedback,
    UsageFigures, UsageLine, UsageLineWords, conversation_group, conversation_time, insert_transcript, usage_count,
    usage_speed, usage_time, word_count,
};
pub use chip::{Chip, ChipHue, ChipMenuAlign, ChipResponse, ChipSize, ChipTone, ChipWords, TagChips};
pub use chip_bar::{ChipBar, ChipBarWords};
pub use choice::{
    Checkbox, CheckboxQuiet, CheckboxTone, Choice, ChoiceList, ChoiceListResponse, Segmented, SegmentedOptionWidth,
    SegmentedSize, SegmentedVariant, SwatchGroup, Tabs, TabsVariant, checkbox_list,
};
pub use clip_timeline::{
    CLIP_TIMELINE_FIT_PPS, CLIP_TIMELINE_FIT_ROOM, CLIP_TIMELINE_ZOOM_MAX, CLIP_TIMELINE_ZOOM_MIN, ClipChange,
    ClipDrop, ClipTimeline, ClipTimelineResponse, ClipTimelineWords, ClipTrackKind, DragData, KindColor, TimelineClip,
    TimelineTrack, TrackChange, clip_fit_zoom, clip_tick_step, format_timecode, place_clip, snap_time, zoom_step,
};
pub use code_editor::regex;
pub use code_editor::{
    ActiveLine, CodeCompletion, CodeEditor, CodeEditorResponse, CodeEditorWords, CodeLanguage, CodeMark, CodeProblem,
    CodeSize, CodeTag, CodeToken, CodeVariant, LARGE_DOCUMENT, MarkTone, SchemaLookup, YamlVersion,
};
pub use code_readout::{CodeReadout, CodeReadoutSize, CodeReadoutVariant, CodeReadoutWords, code_chunks, spoken_code};
pub use color_field::{
    ColorField, ColorFieldWords, ColorSwatch, Hsv, alpha_of, from_hsv, read_color, read_color_alpha, to_hsv, with_alpha,
};
pub use commands::{
    AppearanceCommandWords, appearance_commands, place_commands, place_of, press_of, run_appearance_command,
};
pub use comment_thread::{
    CommentComposer, CommentComposerResponse, CommentComposerWords, CommentThread, CommentThreadResponse,
    CommentThreadWords, QUICK_REACTIONS, ThreadComment,
};
pub use component_section::{ComponentSection, ComponentSectionResponse, ComponentSectionWords};
pub use consequences::{Consequence, ConsequenceList, ConsequenceListWords};
pub use contents::{ContentsEntry, TableOfContents, TableOfContentsWords};
pub use countdown::{
    Countdown, CountdownResponse, CountdownShape, CountdownWords, countdown_at, countdown_text, now_ms,
};
pub use dashboard::{
    DashboardGrid, DashboardPanel, GridCells, PanelFigure, PanelSpan, body_room, cell_height, panel_failure,
    report_natural_height, took_room,
};
pub use datetime::{
    DateField, DateFieldResponse, DateFieldWords, DateTimeField, DateTimeFieldResponse, DateTimeFieldWords, Moment,
};
pub use departure_board::{
    DEPARTURE_BOARD_WIDE, Departure, DepartureBoard, DepartureBoardSize, DepartureBoardWords, DepartureStatus,
    DepartureTone, rows_that_fit,
};
pub use detail_pane::{DetailPane, DetailSection};
pub use detection_gallery::{DetectionGallery, DetectionGalleryMin, DetectionGalleryWords, Sighting, SightingFrame};
pub use detection_overlay::{DetectionLook, DetectionOverlay, DetectionOverlayResponse, DetectionOverlayWords};
pub use detection_timeline::{DetectionTimeline, DetectionTimelineWords, TimelineSpan};
pub use diff_view::{DiffKind, DiffLine, DiffRow, DiffView, DiffViewWords, diff_counts, diff_lines, fold_diff};
pub use display::{
    Alert, Badge, BadgeVariant, Banner, BannerTone, BannerWords, Card, Separator, Skeleton, TextLink, Unfoldable,
};
pub use document_tabs::{DocumentTab, DocumentTabs, DocumentTabsResponse, DocumentTabsWords};
pub use dot::Dot;
pub use download_button::{
    DownloadAsked, DownloadButton, DownloadButtonResponse, DownloadButtonWords, DownloadState, ProgressRing,
    download_share, format_percent,
};
pub use edit_preview::{EditPreview, EditPreviewView};
pub use emoji_picker::{
    EmojiPicker, EmojiPickerPopover, EmojiPickerPopoverResponse, EmojiPickerResponse, EmojiPickerWords, PopoverAlign,
    PopoverSide, emoji_recent_storage_id, recent_after,
};
pub use empty::Empty;
pub use fields::{
    DueState, DueText, Field, FieldIssue, FieldOutput, FieldWords, FormBar, QuickAdd, RequiredMark, SaveBar,
    SaveBarResponse, SaveBarWords, SearchField, SwitchField, due_state, field, form_bar, pane_toolbar, toolbar,
    toolbar_search,
};
pub use file_field::{
    AttachmentFile, AttachmentList, FileField, FileFieldResponse, FileFieldState, FileFieldWords, FileLimits,
    FileRefusal, PickedFile, RefusalReason, check_files,
};
pub use file_preview::{FileKind, FilePreview, FilePreviewWords, format_size, parse_csv};
pub use filter_chip::{
    FilterChip, FilterChipOrder, FilterChipResponse, FilterChipWords, said_options, said_options_in,
};
pub use filters::{
    Filter, FilterBar, FilterBarWords, FilterField, FilterOperator, FilterOperatorWords, FilterType, FilterValue,
    ListViewState, OptionMark, OptionRow, SavedView, SavedViews, SavedViewsAsked, SavedViewsWords, filter_rows,
    matches_filter, operator_word, said_filter, same_filters,
};
pub use form_fields::{
    ComputedField, ComputedFieldWords, IssueCount, IssueCountWords, IssueEntry, RepeatedGroup, RepeatedGroupWords,
    RepeatedOutcome, YesNoField, YesNoFieldWords,
};
pub use frame::{
    AppBar, Crumb, DesktopWindow, PhoneNav, Rail, RailAction, RailActions, RailActiveStyle, RailBody, RailCollapse,
    RailDrop, RailEntry, RailGroup, RailMode, RailReorder, RailTitleStyle, RailWords, Shell, ShellPanel,
    ShellPanelResponse, ShellPanelWords, ShellPart, ShellWords, StatusLine, StatusServer, StatusTone, TopBar,
    desktop_viewport, is_phone, state_shell_trail,
};
pub use freshness::{
    Freshness, FreshnessState, FreshnessThresholds, FreshnessWords, freshness_of, freshness_text, freshness_tick,
    freshness_time, freshness_time_in,
};
pub use info::info_tip;
pub use inline_code::{InlineCode, InlineCodeTone};
pub use inline_edit::{InlineEdit, InlineEditLook, InlineEditWords};
pub use item::{Item, ItemDescription, ItemSize, ItemVariant, item_group};
pub use item_card::{
    CardFact, ItemCard, ItemCardWords, SortableGrid, SortableHandle, SortableOutcome, SortableRow, SortableWords,
};
pub use json_schema::json_schema_2020_12;
pub use json_tree::{JsonTree, JsonTreeWords};
pub use kiosk::{
    KIOSK_FIGURE_MIN, KIOSK_STAGE_MIN, KIOSK_WIDE, Kiosk, KioskResponse, KioskScale, kiosk_aside_width, kiosk_gap,
    kiosk_room_scale,
};
pub use layout::{AsideWidth, Columns, Gap, Split, SplitPane, Stack};
pub use letter::{Letter, LetterResponse, LetterSender, LetterWords};
pub use line_badge::{LineBadge, LineBadgeSize};
pub use list_row::{ListRow, ListRows, RowAside, RowMark};
pub use log_view::{
    LogLevel, LogLine, LogView, LogViewResponse, LogViewWords, ShownLogLine, log_level_counts, log_query_ranges,
    shown_log_lines,
};
pub use markdown::{
    Markdown, MarkdownEmbed, MarkdownFrontmatter, MarkdownInlineCode, MarkdownLinkLabel, MarkdownPart,
    MarkdownResolveUrl, MarkdownResponse, MarkdownScale, MarkdownUrlUse, MarkdownWords, MeasureAlign,
    frontmatter_properties, heading_id, markdown_section, split_frontmatter,
};
pub use media_controls::{
    LiveMark, MEDIA_RATES, PlayButton, PlayWords, Position, PositionResponse, RateMenu, SEEK_LARGE_STEP, SEEK_STEP,
    TransportButton, TransportGlyph, TransportSize, VolumeControl, VolumeResponse, VolumeWords, format_rate,
    format_remaining, format_time, paint_pause, paint_play, paint_skip, volume_icon,
};
pub use media_slider::{MediaRange, MediaSlider, MediaSliderResponse, MediaTone};
pub use menu::{
    CommandGroup, CommandPalette, DropdownMenu, MenuItem, MenuSide, PaletteFilter, PaletteFoot, PaletteOutcome,
    PaletteSearch, PaletteTone, PaletteWords, RowArtwork, command_score, palette_shortcut, term_score,
};
pub use message_composer::{
    FenceLanguage, MessageComposer, MessageComposerMode, MessageComposerResponse, MessageComposerWords, MessageFormat,
    MessageSchedule, composer_action, fence_languages,
};
pub use meta_line::{MetaLine, MetaLineResponse};
pub use meter::{Meter, MeterOptimum, MeterTone, meter_tone};
pub use mini_month::{MiniMonth, MiniMonthResponse, MiniMonthWords};
pub use money::{
    LineItem, LineItems, LineItemsWords, Money, MoneyChoiceField, MoneyChoiceFieldWords, MoneyField, MoneyWords,
};
pub use not_found::{NotFound, NotFoundWords};
pub use notification_inbox::{InboxResponse, Notice, NoticeTone, NotificationInbox, NotificationInboxWords};
pub use number_field::{NumberField, NumberFieldIssue, NumberFieldWords, read_number, write_number};
pub use one_time_code_field::{
    CodeCharacters, OneTimeCodeField, OneTimeCodeFieldResponse, code_from_paste, code_groups,
};
pub use overlay::{
    ConfirmAnswer, ConfirmDialog, DetailPlacement, Dialog, DialogShell, Select, ShellAnswer, Tooltip, TooltipAlign,
    TooltipSide, UnsavedChangesWords, tooltip, tooltip_aside, tooltip_group, tooltip_keys, tooltip_shown,
    unsaved_changes,
};
pub use page::{
    Page, PageHeader, PageHeaderResponse, PageHeaderWords, PageState, PageStateHeading, PageStateTone, PageStateWords,
    ToolbarItem,
};
pub use pane_header::{PaneHeader, PaneHeaderSize, PaneHeaderVariant, PaneTitle, section_title_weight};
pub use pane_tabs::{PaneAction, PaneSide, PaneTab, PaneTabs, PaneTabsResponse, PaneTabsSize, PaneTabsWords};
pub use panel_menu::{PanelAsked, PanelMenu, PanelWindow, PanelWords, body_drawn, panel_away, quiet_tools, windowed};
pub use panel_state::{PanelStateWords, StaleMark, loading_bar, long_wait};
pub use panes::{
    Inspector, InspectorWords, SidePanel, SidePanelResponse, SidePanelSide, SidePanelWords, SoleTab, SubNav,
    SubNavFrom, SubNavResponse, SubNavWords, group_label, group_label_galley, group_label_text, inspector_section,
    panel_section, panel_section_actions, panel_section_last,
};
pub use period_picker::{PeriodPicker, PeriodPickerResponse, PeriodPickerWords};
pub use person::{AccountAction, AccountMenu, AccountWords, AvatarSize, PersonAvatar, initials, kind_of};
pub use phone_number::{PhoneNumber, PhoneNumberWords, tel_href};
pub use picture_zones::{
    PicturePoint, PictureZone, PictureZones, PictureZonesResponse, PictureZonesWords, ZoneKind, ZoneTone,
};
pub use playback_timeline::{
    LIVE_SNAP, PlaybackTimeline, PlaybackTimelineResponse, PlaybackTimelineWords, playback_readout, scrub_time,
    step_time,
};
pub use problem::{Problem, ProblemTone, ProblemWords};
pub use progress::{
    Check, CheckList, CheckStatus, Progress, ProgressCell, ProgressCellState, ProgressCellTone, ProgressCellWords,
    check_tree, progress_count_chars, progress_done, progress_share, progress_state, worst_status,
};
pub use prompt::{PromptAnswer, PromptCheck, PromptDialog, PromptWords};
pub use property_row::{PROPERTY_LABEL_WIDTH, PropertyGroup, PropertyRow, PropertyRowSize};
pub use range_select::{RangePress, range_between, range_select};
pub use rating::{Rating, RatingWords};
pub use reaction_bar::{ReactionBar, ReactionBarSize, ReactionBarWords};
pub use reference_field::{
    Reference, ReferenceField, ReferenceFieldWords, ReferenceSearch, accepts_reference, filter_references, reference_of,
};
pub use repeat_field::{
    RepeatField, RepeatFieldWords, RepeatFrequency, RepeatRule, WORKING_DAYS, describe_repeat, is_working_days,
    ordinal, repeat_days, repeat_line, weekday_of, weekdays_of,
};
pub use run_timeline::{RunTimeline, RunTimelineResponse, RunTimelineWords, TimelineLane, TimelineRun, format_shift};
pub use schema_form::{
    IssueSaid, IssueTone, MapEntry, MapRow, SchemaForm, SchemaFormLayout, SchemaFormResponse, SchemaFormWords,
    SchemaIssue, SchemaIssueKind, SchemaPath, SchemaWidget, ServerIssue, ShownIssue, accept_of, blank_item,
    initial_value, object_of, pointer, read_scalar, repeated_keys, rows_of, say_issue, scalar_union, schema_issues,
    unset_choice, vector_length, widget_of, without_deferred,
};
pub use search::{Search, SearchPreview, SearchResponse, SearchWords};
pub use search_results::{
    KIND_FACET, SearchChosen, SearchFacet, SearchFacetValue, SearchGroup, SearchResult, SearchResults,
    SearchResultsResponse, SearchResultsWords, toggle_chosen,
};
pub use secret_field::{SecretField, SecretFieldWords};
pub use section::{DescriptionLayout, DescriptionList, PersonRow, Section, SectionTone, Timeline, TimelineEvent};
pub use series_scope_dialog::{
    SeriesAction, SeriesScope, SeriesScopeAnswer, SeriesScopeDialog, SeriesScopeDialogWords,
};
pub use server_menu::{ServerCheck, ServerMenu, ServerMenuResponse, ServerMenuWords, ServerOwnState, ServerState};
pub use service_notice::{
    ServiceNotice, ServiceNoticeKind, ServiceNoticeLine, ServiceNoticeLink, ServiceNoticeResponse, ServiceNoticeWords,
};
pub use settings::{
    PhoneStart, ResetScope, SettingRow, SettingsDialog, SettingsOutcome, SettingsSection, SettingsWords, ThemeWords,
    setting_row, setting_row_below, setting_row_found_by, theme_settings, theme_settings_listed, theme_settings_of,
};
pub use sheet::{DetailSheet, DetailSheetWords};
pub use shortcuts::{
    KeyBinding, PressPlace, SEQUENCE_TIMEOUT, Shortcut, ShortcutGroup, ShortcutsDialog, ShortcutsDialogWords,
    key_labels, offer_bindings, offered_bindings, shortcut_groups, shortcut_pressed,
};
pub use show_more::{ShowMore, ShowMoreWords};
pub use sign_in::{SignIn, SignInFact, SignInValues, SignInWords};
pub use sign_in_art::{FlowEdge, FlowLines, FlowNode, FlowNodes, LevelBars, flow_graph, level_heights, seeded};
pub use slider_field::{Slider, SliderField};
pub use sound_visualizer::{
    SOUND_RAMPS, SoundAlign, SoundKind, SoundRampBy, SoundRange, SoundVisualizer, sound_middle, sound_ramp,
};
pub use speak_button::{SpeakButton, SpeakButtonWords, SpeakPress, SpeakState, paint_square, speak_press};
pub use star_button::{StarButton, StarButtonWords};
pub use stat::{ChangeDirection, KpiRow, Stat, StatTiles, sparkline};
pub use stat_panel::{StatColorMode, StatPanel, StatWords, Threshold, format_compact, format_value, threshold_color};
pub use status_wall::{
    StatusTile, StatusWall, StatusWallResponse, StatusWallWords, WALL_STATUSES, WallStatus, WallTile,
    status_wall_columns, wall_columns, wall_series_points,
};
pub use swatch_picker::{PaintSwatch, SwatchOption, SwatchPicker, SwatchPicture, SwatchSize};
pub use switch::Switch;
pub use table::{
    Aggregate, Cell, CellEdit, CellFocus, CellRun, Column, DataTable, GroupLabel, ReadOutcome, RowActions, RowCard,
    StackLayout, StackPlace, StackTitle, TableOutput, TableState, TableVariant, TableWords, Validate, sum_aggregate,
};
pub use table_edit::{EditWords, Editor};
pub use tags_field::{TagsField, TagsFieldWords};
pub use task_card::{
    TaskAction, TaskActionConfirm, TaskCard, TaskCardResponse, TaskCardWords, TaskEnd, TaskState, format_elapsed,
};
pub use text_field::{FieldSize, Input, TextField, TextFieldResponse};
pub use threshold_legend::{ThresholdLayout, ThresholdLegend, ThresholdWords, threshold_bands};
pub use time::{relative_time, relative_time_short};
pub use time_axis::timeline_ticks;
pub use time_field::{TimeField, TimeFieldResponse, TimeFieldWords, read_time};
pub use toast::{Toast, ToastKind, ToastPriority, Toaster, ToasterWords, close_toast, toast_acted, toasts};
pub use tour::{Tour, TourSide, TourStep, TourWords, tour_target};
pub use track_card::{TrackCard, TrackCardResponse, TrackCardWords, TrackState};
pub use track_glyph::{TrackGlyph, TrackGlyphSize, TrackKind, TrackNameWords};
pub use track_roster::{
    TrackRoster, TrackRosterItem, TrackRosterResponse, TrackRosterSort, TrackRosterState, TrackRosterWords,
    TrackThumbnail, track_filter_fields,
};
pub use tree::{
    CanMove, Tree, TreeAccepts, TreeBand, TreeChildrenVersion, TreeCut, TreeDropPart, TreeLoad, TreeLoads, TreeNode,
    TreeNodeOf, TreeOrder, TreeRenameCheck, TreeResponse, TreeRow, TreeRowToggle, TreeSearch, TreeSelectionBehavior,
    TreeStatus, TreeTrail, TreeUnavailable, TreeWords, drop_part, label_tail, move_tree_node, rename_tree_node,
    tail_starts, tree_ancestors, tree_children, tree_matches, tree_node, visible_rows, visible_rows_in,
};
pub use tree_select::{TreeSelect, TreeSelectResponse, TreeSelectWords};
pub use uptime::{UptimeBar, UptimeBarWords, UptimeDay, format_uptime, overall_uptime, uptime_color};
pub use vector_field::{VectorAxes, VectorField, VectorFieldWords};
pub use video_follow::{VideoFollow, VideoFollowWords, follow_region};
pub use video_player::{
    PictureRegion, VIDEO_SKIP, VideoPlayer, VideoPlayerResponse, VideoPlayerWords, VideoQuality, cut_corners,
    video_controls, view_rect, with_video_controls,
};
pub use waveform::{AudioScrubber, AudioScrubberResponse, Waveform, static_levels};
pub use week::{CalendarEvent, PlacedEvent, WeekGrid, WeekGridResponse, layout_day};
pub use windowed_pane::{WindowedAside, WindowedPane, WindowedPaneWhere, WindowedPaneWords, windowed_pane_button};

use egui::{Color32, CornerRadius, Painter, Rect, Response, Stroke, StrokeKind, Ui};

use crate::Tokens;

/// How much a disabled control keeps, as `opacity-50` does.
pub(crate) const DISABLED: f32 = 0.5;

/// Whether `key` was pressed this frame, as `InputState::key_pressed` reads it (any modifiers,
/// key repeats too), taking its presses out of the queue when it was: a focused control that acts
/// on a key keeps it from a container that also answers it (a scroll area on Page Up and Page
/// Down, Home and End). Called only in the branch that acts, so a key the control leaves stays.
pub(crate) fn take_key(input: &mut egui::InputState, key: egui::Key) -> bool {
    let before = input.events.len();
    input
        .events
        .retain(|event| !matches!(event, egui::Event::Key { key: k, pressed: true, .. } if *k == key));
    input.events.len() != before
}

/// The keyboard focus outline: 2px in `ring`, 2px off the control, as `focus-visible:outline-2
/// outline-offset-2` draws it.
/// Whether a response's focus is to be shown, as the web's `:focus-visible`: it has the focus and
/// the last thing pressed was a key rather than the pointer, so a button pressed by the pointer
/// wears no ring while Tab onto it shows one. Before anything is pressed a focus given by the app
/// shows, as a browser does.
pub(crate) fn focus_visible(ctx: &egui::Context, response: &Response) -> bool {
    response.has_focus() && keyboard_last(ctx)
}

/// Whether the last press was a key's rather than the pointer's, read once a pass.
fn keyboard_last(ctx: &egui::Context) -> bool {
    let id = egui::Id::unique("sokkel-keyboard-last");
    let pass = ctx.cumulative_pass_nr();
    if let Some((seen, keyboard)) = ctx.data(|d| d.get_temp::<(u64, bool)>(id))
        && seen == pass
    {
        return keyboard;
    }
    let before = ctx
        .data(|d| d.get_temp::<(u64, bool)>(id))
        .is_none_or(|(_, keyboard)| keyboard);
    let (pointer, key) = ctx.input(|i| {
        (
            i.pointer.any_pressed(),
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::Key { pressed: true, .. })),
        )
    });
    let keyboard = if key {
        true
    } else if pointer {
        false
    } else {
        before
    };
    ctx.data_mut(|d| d.insert_temp(id, (pass, keyboard)));
    keyboard
}

pub(crate) fn focus_ring(painter: &Painter, tokens: &Tokens, rect: Rect, radius: CornerRadius, response: &Response) {
    if response.has_focus() {
        let outer = CornerRadius::from(radius.nw.saturating_add(2));
        painter.rect_stroke(
            rect.expand(2.0),
            outer,
            Stroke::new(2.0, tokens.color("ring")),
            StrokeKind::Outside,
        );
    }
}

/// The keyboard focus outline drawn inside a control, for one at the window's edge whose outline
/// outside would be cut off (the top bar's buttons on a phone, the spec's `phone+focus`):
/// `focus-ring-width` in `ring`, `focus-ring-offset` inside the control's edge.
pub(crate) fn focus_ring_inset(
    painter: &Painter,
    tokens: &Tokens,
    rect: Rect,
    radius: CornerRadius,
    response: &Response,
) {
    if response.has_focus() {
        let width = tokens.length("focus-ring-width");
        let inset = tokens.length("focus-ring-offset") + width;
        let inner = CornerRadius::from(radius.nw.saturating_sub(inset as u8));
        painter.rect_stroke(
            rect.shrink(inset),
            inner,
            Stroke::new(width, tokens.color("ring")),
            StrokeKind::Outside,
        );
    }
}

/// A paint's ground, as sokkel-design resolves it for a part in a state; the token `or` names
/// where a theme lacks the paint (the paint check fails a paint egui reads that is missing).
pub(crate) fn ground(tokens: &Tokens, key: &str, or: &str) -> Color32 {
    tokens
        .paint(key)
        .and_then(|p| p.ground)
        .unwrap_or_else(|| tokens.color(or))
}

/// A paint's edge, as `ground`.
pub(crate) fn edge(tokens: &Tokens, key: &str, or: &str) -> Color32 {
    tokens
        .paint(key)
        .and_then(|p| p.edge)
        .unwrap_or_else(|| tokens.color(or))
}

/// A paint's ink, as `ground`.
pub(crate) fn ink(tokens: &Tokens, key: &str, or: &str) -> Color32 {
    tokens
        .paint(key)
        .and_then(|p| p.ink)
        .unwrap_or_else(|| tokens.color(or))
}

/// The paint keys egui's parts read, for the paint check.
pub const PAINTS_READ: &[&str] = &[
    "stat-panel.base.rest.tile",
    "stat-panel.base.hover.tile",
    "stat-panel.base.good.delta",
    "stat-panel.base.bad.delta",
    "stat-panel.base.hover.tool",
    "stat-panel.base.rest.track",
    "stat-panel.base.filled.track",
    "stat-panel.base.rest.tick",
    "stat-panel.base.filled.tick",
    "call-stage.base.rest.container",
    "call-stage.base.focus.container",
    "call-bar.base.rest.frame",
    "call-bar.base.rest.bar",
    "call-bar.base.rest.control",
    "call-bar.base.hover.control",
    "call-bar.base.pressed.control",
    "call-bar.base.open.control",
    "call-bar.base.off.control",
    "call-bar.base.off+hover.control",
    "call-bar.base.rest.devices",
    "call-bar.base.hover.devices",
    "call-bar.base.open.devices",
    "call-bar.base.off.devices",
    "call-bar.base.off+hover.devices",
    "call-bar.base.rest.leave",
    "call-bar.base.hover.leave",
    "repeat-field.base.rest.weekdays",
    "repeat-field.base.pressed.weekdays",
    "repeat-field.base.rest.summary",
    "dropdown-menu.base.rest.popup",
    "dropdown-menu.base.highlighted.item",
    "dropdown-menu.base.destructive+highlighted.item",
    "dialog.base.rest.box",
    "dialog.base.rest.backdrop",
    "dialog.base.nested.nestedShade",
    "dialog.base.rest.footer",
    "tooltip.base.rest.box",
    "tooltip.base.rest.arrow",
    "select.base.highlighted.row",
    "text-field.base.rest.control",
    "text-field.base.focus.control",
    "text-field.base.invalid.control",
    "text-field.base.invalid+focus.control",
    "badge.default.rest.container",
    "badge.secondary.rest.container",
    "badge.destructive.rest.container",
    "badge.outline.rest.container",
    "badge.ghost.rest.container",
    "badge.ghost.hover.container",
    "badge.link.rest.container",
    "badge.link.hover.container",
    "badge.kind-blue.rest.container",
    "badge.kind-green.rest.container",
    "badge.kind-jade.rest.container",
    "badge.kind-pink.rest.container",
    "badge.kind-teal.rest.container",
    "badge.kind-violet.rest.container",
    "chip.neutral.rest.container",
    "chip.neutral.selected.container",
    "chip.good.rest.container",
    "chip.good.selected.container",
    "chip.critical.rest.container",
    "chip.critical.selected.container",
    "chip.warning.rest.container",
    "chip.warning.selected.container",
    "chip.info.rest.container",
    "chip.info.selected.container",
    "chip.outline.rest.container",
    "chip.outline.selected.container",
    "chip.absent.rest.container",
    "chip.hue-1.rest.container",
    "chip.hue-1.selected.container",
    "chip.hue-2.rest.container",
    "chip.hue-2.selected.container",
    "chip.hue-3.rest.container",
    "chip.hue-3.selected.container",
    "chip.hue-4.rest.container",
    "chip.hue-4.selected.container",
    "chip.hue-5.rest.container",
    "chip.hue-5.selected.container",
    "chip.hue-blue.rest.container",
    "chip.hue-blue.selected.container",
    "chip.hue-green.rest.container",
    "chip.hue-green.selected.container",
    "chip.hue-jade.rest.container",
    "chip.hue-jade.selected.container",
    "chip.hue-pink.rest.container",
    "chip.hue-pink.selected.container",
    "chip.hue-teal.rest.container",
    "chip.hue-teal.selected.container",
    "chip.hue-violet.rest.container",
    "chip.hue-violet.selected.container",
    "table.base.selected.row",
    "table.base.opened.row",
    "table.base.selected.card",
    "table.base.opened.card",
    "chip.base.focus.face",
    "chip.base.rest.remove",
    "chip.base.hover.remove",
    "detail-pane.base.rest.section",
    "detail-pane.base.rest.heading",
    "detail-pane.base.rest.term",
    "side-panel.base.rest.section",
    "side-panel.base.rest.heading",
    "freshness.base.rest.words",
    "freshness.base.live.words",
    "freshness.base.stale.words",
    "freshness.base.lost.words",
    "freshness.base.rest.dot",
    "freshness.base.live.dot",
    "freshness.base.stale.dot",
    "freshness.base.lost.dot",
    "alert-ticker.base.rest.container",
    "alert-ticker.base.hover.item",
    "alert-ticker.base.focus.item",
    "alert-ticker.base.rest.dot",
    "alert-ticker.base.critical.dot",
    "alert-ticker.base.warning.dot",
    "alert-ticker.base.good.dot",
    "alert-ticker.base.quiet.dot",
    "alert-ticker.base.rest.when",
    "alert-ticker.base.rest.position",
    "alert-ticker.base.rest.empty",
    "status-wall.base.rest.tile",
    "status-wall.base.up.tile",
    "status-wall.base.degraded.tile",
    "status-wall.base.down.tile",
    "status-wall.base.unknown.tile",
    "status-wall.base.hover.tile",
    "status-wall.base.selected.tile",
    "status-wall.base.focus.tile",
    "status-wall.base.up.glow",
    "status-wall.base.degraded.glow",
    "status-wall.base.down.glow",
    "status-wall.base.rest.caption",
    "status-wall.base.rest.name",
    "status-wall.base.up.status",
    "status-wall.base.degraded.status",
    "status-wall.base.down.status",
    "status-wall.base.unknown.status",
    "status-wall.base.rest.value",
    "status-wall.base.rest.unit",
    "status-wall.base.rest.detail",
    "status-wall.base.up.series",
    "status-wall.base.degraded.series",
    "status-wall.base.down.series",
    "status-wall.base.unknown.series",
    "service-notice.base.rest.mark",
    "service-notice.base.incident.mark",
    "service-notice.base.work.mark",
    "service-notice.base.rest.times",
    "service-notice.base.rest.head",
    "service-notice.base.rest.link",
    "departure-board.base.rest.container",
    "departure-board.base.rest.head",
    "departure-board.base.rest.row",
    "departure-board.base.rest.status",
    "departure-board.base.rest.mark",
    "departure-board.base.rest.via",
    "departure-board.base.rest.empty",
    "task-card.base.rest.container",
    "task-card.base.selected.container",
    "task-card.base.rest.elapsed",
    "track-glyph.base.rest.shape",
    "track-card.base.rest.container",
    "track-card.base.hover.container",
    "track-card.base.selected.container",
    "track-card.base.focus.container",
    "track-card.base.rest.code",
    "track-card.base.rest.detail",
    "filter-chip.unset.rest.container",
    "filter-chip.unset.rest.face",
    "filter-chip.unset.hover.face",
    "filter-chip.unset.open.face",
    "filter-chip.set.rest.container",
    "filter-chip.set.rest.face",
    "filter-chip.set.hover.face",
    "filter-chip.set.open.face",
    "filter-chip.base.rest.facet",
    "filter-chip.base.rest.operator",
    "filter-chip.base.rest.value",
    "filter-chip.base.rest.chevron",
    "filter-chip.base.rest.remove",
    "filter-chip.base.hover.remove",
    "filter-chip.base.focus.remove",
    "filter-chip.unset.focus.container",
    "filter-chip.unset.focus.face",
    "filter-chip.unset.focus+hover.face",
    "filter-chip.unset.focus+open.face",
    "filter-chip.set.focus.container",
    "filter-chip.set.focus.face",
    "filter-chip.set.focus+hover.face",
    "filter-chip.set.focus+open.face",
    "filter-bar.base.rest.add",
    "filter-bar.base.hover.add",
    "filter-bar.base.open.add",
    "filter-bar.base.focus.add",
    "filter-bar.base.rest.clear",
    "filter-bar.base.hover.clear",
    "dropdown-menu.base.rest.checkItem",
    "dropdown-menu.base.highlighted.checkItem",
    "dropdown-menu.base.rest.separator",
];

/// A popup's surface (a select's list, a menu, a submenu, the account menu): the popover's
/// ground, the surface's corners, a 1px `border-strong` edge and `elevation-pop`'s shadow.
/// Keys written for a reader, as a key cap or a menu's shortcut says them: the text in `role`,
/// spaced by `spacing`, with "⌘" drawn as Lucide's command glyph, since the text faces have none.
/// Its ink is the painter's, as the galley is drawn.
pub fn keys_galley(
    ui: &egui::Ui,
    tokens: &Tokens,
    role: crate::TextRole,
    keys: &str,
    spacing: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    let style = ui.style();
    let size = role.font(tokens).size;
    let mut add = |rich: egui::RichText| {
        rich.append_to(&mut job, style, egui::FontSelection::Default, egui::Align::Center);
    };
    // the modifier keys' symbols, which the text faces lack, as their icons
    let symbol = |c: char| match c {
        '⌘' => Some(crate::Icon::Command),
        '⇧' => Some(crate::Icon::ArrowBigUp),
        '⌥' => Some(crate::Icon::Option),
        '⌃' => Some(crate::Icon::ChevronUp),
        '↵' => Some(crate::Icon::CornerDownLeft),
        _ => None,
    };
    let mut run = String::new();
    for c in keys.chars() {
        match symbol(c) {
            Some(icon) => {
                if !run.is_empty() {
                    add(role
                        .rich(tokens, std::mem::take(&mut run))
                        .extra_letter_spacing(spacing));
                }
                add(egui::RichText::new(char::from(icon).to_string()).font(crate::icons::font(size)));
            }
            None => run.push(c),
        }
    }
    if !run.is_empty() {
        add(role.rich(tokens, run).extra_letter_spacing(spacing));
    }
    ui.painter().layout_job(job)
}

pub(crate) fn popup_frame(tokens: &Tokens) -> egui::Frame {
    egui::Frame::new()
        .fill(ground(tokens, "dropdown-menu.base.rest.popup", "popover"))
        .stroke(Stroke::new(
            1.0,
            edge(tokens, "dropdown-menu.base.rest.popup", "border-strong"),
        ))
        .corner_radius(tokens.radius("surface"))
        .shadow(tokens.shadow("elevation-pop"))
}

/// A boxed dialog's surface (a dialog, the settings dialog, the palette): a popup's, wearing
/// `elevation-dialog`, or `elevation-pop` until a theme has the dialog's own.
pub(crate) fn dialog_frame(tokens: &Tokens) -> egui::Frame {
    let shadow = if tokens.shadows("elevation-dialog").is_empty() {
        tokens.shadow("elevation-pop")
    } else {
        tokens.shadow("elevation-dialog")
    };
    popup_frame(tokens).shadow(shadow)
}

/// `text` with line breaks put where CSS `text-wrap: pretty` puts them: in each paragraph that
/// `lay` wraps onto two lines or more and whose last line is one word, the word before it goes
/// down with it, when the two fit on a line, so no word stands alone at the end.
pub(crate) fn pretty_breaks(text: &str, lay: impl Fn(&str) -> std::sync::Arc<egui::Galley>) -> String {
    text.split('\n')
        .map(|paragraph| pretty_paragraph(paragraph, &lay))
        .collect::<Vec<_>>()
        .join("\n")
}

fn pretty_paragraph(paragraph: &str, lay: &impl Fn(&str) -> std::sync::Arc<egui::Galley>) -> String {
    let galley = lay(paragraph);
    let rows: Vec<String> = galley.rows.iter().map(|row| row.text()).collect();
    let count = rows.len();
    if count < 2 || rows.concat() != paragraph {
        return paragraph.to_owned();
    }
    let last = rows[count - 1].trim();
    let before = rows[count - 2].trim_end();
    if last.is_empty() || last.contains(char::is_whitespace) {
        return paragraph.to_owned();
    }
    let Some(cut) = before.rfind(char::is_whitespace) else {
        return paragraph.to_owned();
    };
    let tail = format!("{}{}", &rows[count - 2][cut..], rows[count - 1]);
    let tail = tail.trim_start();
    if lay(tail).rows.len() > 1 {
        return paragraph.to_owned();
    }
    format!("{}{}\n{tail}", rows[..count - 2].concat(), before[..cut].trim_end())
}

/// A control's height on this window: `height`, and at least a finger on a phone, as the web's
/// `max-md:min-h-finger` (buttons, inputs, search fields, a select's trigger).
pub(crate) fn finger_tall(ctx: &egui::Context, tokens: &Tokens, height: f32) -> f32 {
    if is_phone(ctx) {
        height.max(tokens.length("spacing-finger"))
    } else {
        height
    }
}

/// Senses a small trigger drawn at `rect`, such as a menu's ellipsis: on a phone the hit area is a
/// finger square centered on it (and the trigger, where it is larger), as the web's `FINGER_HIT`,
/// while the trigger keeps its drawn size; the response's rect is `rect`. A dropdown menu or a
/// tooltip is shown for a trigger already sensed and cannot widen it, so a trigger an app draws
/// itself takes its finger hit area here, as the library's own do.
pub fn finger_hit(ui: &Ui, rect: Rect, id: egui::Id, sense: egui::Sense) -> Response {
    let hit = if is_phone(ui.ctx()) {
        let side = crate::tokens(ui.ctx()).length("spacing-finger");
        Rect::from_center_size(rect.center(), egui::vec2(side, side)).union(rect)
    } else {
        rect
    };
    let mut response = ui.interact(hit, id, sense);
    response.rect = rect;
    response
}

/// How tall a one-line row of a list of choices (a menu, a select's list) is: a control tall, as
/// the density sets it, and a finger tall on a phone.
pub(crate) fn choice_row_height(ctx: &egui::Context, tokens: &Tokens) -> f32 {
    if is_phone(ctx) {
        tokens.length("spacing-finger")
    } else {
        tokens.density("control")
    }
}

/// Says `words` to a screen reader over `rect` as a live region, as the web's `role=alert` (said at
/// once, `alert`) or `role=status` (said politely): AccessKit's alert or status role with its
/// assertive or polite liveness, said when it appears and again when its words change.
pub(crate) fn announce(ui: &Ui, id: egui::Id, rect: Rect, alert: bool, words: &str) -> Response {
    let response = ui.interact(rect, id, egui::Sense::hover());
    let role = if alert { egui::Role::Alert } else { egui::Role::Status };
    response.widget_info(|| egui::WidgetInfo::labeled(role, true, words));
    ui.ctx().accesskit_node_builder(id, |node| {
        node.set_live(if alert {
            egui::accesskit::Live::Assertive
        } else {
            egui::accesskit::Live::Polite
        });
    });
    response
}

/// `text` in `text.xs`: its size and line height at the body's weight, as the web's `text-xs`.
pub(crate) fn xs_rich(t: &crate::Tokens, text: impl Into<String>) -> egui::RichText {
    let xs = t.text("xs");
    crate::TextRole::Body
        .rich(t, text)
        .size(xs.size)
        .line_height(Some(xs.line_height))
}

/// A color as a disabled control shows it.
pub(crate) fn dim(color: Color32, enabled: bool) -> Color32 {
    if enabled { color } else { color.gamma_multiply(DISABLED) }
}

/// The busy spinner: three quarters of a ring turning, in `color`; asks for the next frame. An
/// add-on draws its own busy state with it.
pub fn spinner(ui: &Ui, painter: &Painter, center: egui::Pos2, radius: f32, color: Color32) {
    let start = ui.input(|i| i.time) as f32 * 6.0;
    let points: Vec<_> = (0..=24)
        .map(|i| {
            let a = start + i as f32 / 24.0 * std::f32::consts::TAU * 0.75;
            center + radius * egui::vec2(a.cos(), a.sin())
        })
        .collect();
    painter.add(egui::Shape::line(points, Stroke::new(1.5, color)));
    ui.ctx().request_repaint();
}
pub use dashboard_row::{DashboardRow, DashboardRowResponse, DashboardRowWords};
pub use time_range::{
    RangePreset, RangeTimes, RefreshAsked, RefreshControl, RefreshWords, TimeRangePicker, TimeRangeWords, range_fits,
    range_label, range_label_at,
};
pub use variables::{Variable, VariablesBar, VariablesBarResponse, variable_select, variable_toggle};

#[cfg(test)]
mod pretty_tests {
    use super::pretty_breaks;

    /// Lays `text` in the body font at every width from 120 to 400 and checks no paragraph of
    /// two lines or more ends on a word alone, where its last two words fit on one line.
    #[test]
    fn no_word_stands_alone_on_the_last_line() {
        let ctx = egui::Context::default();
        let text = "Rebuild the index after the sync, then run the export again for harbor and juniper.";
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let font = egui::FontId::proportional(14.0);
            for width in 120..400 {
                let width = width as f32;
                let lay = |text: &str| {
                    egui::WidgetText::from(text).into_galley(ui, Some(egui::TextWrapMode::Wrap), width, font.clone())
                };
                let pretty = pretty_breaks(text, lay);
                assert_eq!(pretty.replace('\n', " "), text, "the words kept at {width}");
                let galley = lay(&pretty);
                let rows: Vec<String> = galley.rows.iter().map(|row| row.text()).collect();
                if rows.len() >= 2 {
                    let last = rows[rows.len() - 1].trim();
                    let fits = lay(&format!(
                        "{} {last}",
                        rows[rows.len() - 2].split_whitespace().last().unwrap_or("")
                    ))
                    .rows
                    .len()
                        == 1;
                    assert!(last.contains(' ') || !fits, "a word alone at {width}: {rows:?}");
                }
            }
        });
        out.textures_delta.clear();
    }
}
