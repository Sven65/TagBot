# TBGuildChannel

 Wrapper for a [`serenity::model::prelude::GuildChannel`]
# Attributes
- bitrate :: u32?
- parent_id :: [TBChannelId?](./TBChannelId.md)
- guild_id :: [TBGuildId](./TBGuildId.md)
- kind :: &str
- last_message_id :: [TBMessageId?](./TBMessageId.md)
- last_pin_timestamp :: [TBTimestamp?](./TBTimestamp.md)
- name :: String
- position :: u16
- topic :: String?
- user_limit :: u32?
- nsfw :: bool
- rate_limit_per_user :: u16?
- rtc_region :: String?
- video_quality_mode :: [TBVideoQualityMode?](./TBVideoQualityMode.md)
- message_count :: u32?
- member_count :: u8?
- thread_metadata :: [TBThreadMetadata?](./TBThreadMetadata.md)
- member :: [TBThreadMember?](./TBThreadMember.md)
- default_auto_archive_duration :: u16?
