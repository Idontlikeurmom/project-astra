pub fn platform_label(kind: &str) -> &'static str {
    match kind.trim().to_ascii_lowercase().as_str() {
        "riotgames" => "Riot Games",
        "battlenet" => "Battle.net",
        "bluesky" => "Bluesky",
        "letterboxd" => "Letterboxd",
        "paypal" => "PayPal",
        "reddit" => "Reddit",
        "steam" => "Steam",
        "twitter" | "x" => "X",
        "ebay" => "eBay",
        "crunchyroll" => "Crunchyroll",
        "playstation" => "PlayStation Network",
        "spotify" => "Spotify",
        "xbox" => "Xbox",
        "amazonmusic" | "amazon-music" => "Amazon Music",
        "bungie" => "Bungie.net",
        "domain" => "Domain",
        "epicgames" => "Epic Games",
        "facebook" => "Facebook",
        "github" => "GitHub",
        "roblox" => "Roblox",
        "twitch" => "Twitch",
        "youtube" => "YouTube",
        "instagram" => "Instagram",
        "tiktok" => "TikTok",
        "leagueoflegends" => "League of Legends",
        "skype" => "Skype",
        "mastodon" => "Mastodon",
        "playstation-stg" => "PlayStation Network",
        _ => "Connection",
    }
}

pub fn shows_activity(kind: &str) -> bool {
    matches!(kind.trim().to_ascii_lowercase().as_str(), "spotify" | "xbox" | "playstation" | "playstation-stg" | "crunchyroll")
}

pub fn syncs_friends(kind: &str) -> bool {
    matches!(kind.trim().to_ascii_lowercase().as_str(), "facebook" | "contacts")
}

pub fn has_metadata(kind: &str) -> bool {
    matches!(kind.trim().to_ascii_lowercase().as_str(), "reddit" | "steam" | "letterboxd" | "bluesky" | "twitter" | "x" | "mastodon" | "ebay" | "paypal" | "tiktok")
}

pub fn platform_kind(label: &str) -> &'static str {
    match label.trim().to_ascii_lowercase().as_str() {
        "riot games" | "league of legends" | "riotgames" | "leagueoflegends" => "riotgames",
        "battle.net" | "battlenet" => "battlenet",
        "bluesky" => "bluesky",
        "letterboxd" => "letterboxd",
        "paypal" => "paypal",
        "reddit" => "reddit",
        "steam" => "steam",
        "x" | "twitter" => "twitter",
        "ebay" => "ebay",
        "crunchyroll" => "crunchyroll",
        "playstation network" | "playstation" => "playstation",
        "playstation network (staging)" | "playstation-stg" => "playstation-stg",
        "spotify" => "spotify",
        "xbox" => "xbox",
        "amazon music" | "amazon-music" => "amazon-music",
        "bungie.net" | "bungie" => "bungie",
        "domain" => "domain",
        "epic games" | "epicgames" => "epicgames",
        "facebook" => "facebook",
        "github" => "github",
        "roblox" => "roblox",
        "twitch" => "twitch",
        "youtube" => "youtube",
        "instagram" => "instagram",
        "tiktok" => "tiktok",
        "skype" => "skype",
        "mastodon" => "mastodon",
        _ => "",
    }
}

pub fn own_flow(kind: &str) -> bool {
    matches!(
        platform_kind(kind),
        "crunchyroll" | "xbox" | "playstation" | "playstation-stg" | "domain" | "bluesky" | "mastodon"
    )
}

pub fn authorize_path(kind: &str) -> Option<String> {
    let kind = platform_kind(kind);
    (!kind.is_empty() && !own_flow(kind)).then(|| format!("/connections/{kind}/authorize?"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_map_to_the_client_connect_flow() {
        assert_eq!(authorize_path(platform_kind("Steam")).as_deref(), Some("/connections/steam/authorize?"));
        assert_eq!(authorize_path(platform_kind("X")).as_deref(), Some("/connections/twitter/authorize?"));
        assert_eq!(authorize_path("leagueoflegends").as_deref(), Some("/connections/riotgames/authorize?"));
        assert_eq!(authorize_path(platform_kind("Xbox")), None);
        assert_eq!(authorize_path(platform_kind("Bluesky")), None);
        assert_eq!(authorize_path(platform_kind("Domain")), None);
        assert_eq!(authorize_path(""), None);
        for (name, _, _) in crate::art::connections() {
            assert!(!platform_kind(name).is_empty(), "{name}");
        }
    }
}
