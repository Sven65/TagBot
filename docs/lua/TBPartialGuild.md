# TBPartialGuild

 Wrapper for [`serenity::model::guild::PartialGuild`]
# Attributes
- id :: [TBGuildId](./TBGuildId.md)
- afk_channel_id :: [TBChannelId?](./TBChannelId.md)
- afk_timeout :: u16?
- default_message_notifications :: [TBDefaultMessageNotificationLevel](./TBDefaultMessageNotificationLevel.md)
- widget_enabled :: bool?
- widget_channel_id :: [TBChannelId?](./TBChannelId.md)
- emojis :: HashMap<[TBEmojiId](./TBEmojiId.md), [TBEmoji](./TBEmoji.md)>
- features :: array[String]
- icon :: String?
- mfa_level :: [TBMfaLevel](./TBMfaLevel.md)
- name :: String
- owner_id :: [TBUserId](./TBUserId.md)
- roles :: HashMap<[TBRoleId](./TBRoleId.md), [TBRole](./TBRole.md)>
- splash :: String?
- discovery_splash :: String?
- system_channel_id :: [TBChannelId?](./TBChannelId.md)
- system_channel_flags :: <!> Unknown (Not implemented) <!>
- rules_channel_id :: [TBChannelId?](./TBChannelId.md)
- public_updates_channel_id :: [TBChannelId?](./TBChannelId.md)
- verification_level :: [TBVerificationLevel](./TBVerificationLevel.md)
- description :: String?
- premium_tier :: [TBPremiumTier](./TBPremiumTier.md)
- premium_subscription_count :: u64?
- banner :: String?
- vanity_url_code :: String?
- welcome_screen :: [TBWelcomeScreen?](./TBWelcomeScreen.md)
- approximate_member_count :: u64?
- approximate_presence_count :: u64?
- nsfw_level :: [TBNsfwLevel](./TBNsfwLevel.md)
- max_video_channel_users :: u64?
- max_presences :: u64?
- max_members :: u64?
- stickers :: HashMap<[TBStickerId](./TBStickerId.md), [TBSticker](./TBSticker.md)>
