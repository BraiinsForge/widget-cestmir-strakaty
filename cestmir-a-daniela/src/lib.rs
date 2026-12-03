//! The latest episodes of Čestmír & Daniela, from their playlist on Čestmír Strakatý's channel.

use std::borrow::Cow;

use bmc_wasm_sdk::{Building, Widget, widget};
use deck_youtube_atom::{Avatar, Channel, ChannelConfig, Content, Platform, Social, Source};

const CONFIG: ChannelConfig = ChannelConfig {
    source: Some(Source::Playlist {
        channel: Cow::Borrowed("UCJf7w1Fl5b6yxlCHdC5lOhw"),
        playlist: Cow::Borrowed("PLPK5bz7v9zh1BFEHQrNri-iCeugTjq1Jj"),
    }),
    name: Some(Cow::Borrowed("Čestmír & Daniela")),
    avatar: Avatar::Url(Cow::Borrowed(
        "https://yt3.googleusercontent.com/oFoRlHTLEfORD2GoN7pEwgXq-5NBot52MpQlNLuitLCUwBiUE5kf-ISBF0KgrrMLy2wvbRQJ=s160-c-k-c0x00ffffff-no-rj",
    )),
    content: Content::Videos,
    title_contains: None,
    title_excludes: None,
    socials: Cow::Borrowed(&[Social {
        platform: Platform::Instagram,
        handle: Cow::Borrowed("@cestmirstrakaty"),
    }]),
};

struct CestmirADaniela(Channel);

#[widget]
impl Widget for CestmirADaniela {
    fn init(_me: &Building<Self>) -> Self {
        Self(Channel::new(CONFIG))
    }

    fn render(&mut self, delta_ms: u32) {
        self.0.render(delta_ms);
    }

    fn on_wake(&mut self) {
        self.0.on_wake();
    }

    fn on_touch(&mut self) {
        self.0.on_touch();
    }

    fn on_system_update(&mut self) {
        self.0.on_system_update();
    }

    fn on_network_update(&mut self) {
        self.0.on_network_update();
    }

    fn on_params_update(&mut self) {
        self.0.on_params_update();
    }
}

#[cfg(test)]
mod tests {
    use bmc_wasm_sdk::wasm_test;

    #[wasm_test(
        fuel = 200_000_000,
        reason = "building the fixtures is not part of what is measured"
    )]
    #[cfg_attr(
        debug_assertions,
        ignore = "fuel is measured in the shipped release profile; run it with --release"
    )]
    fn the_costliest_feed_fits_each_callback() {
        deck_youtube_atom::fuel::assert_within_budget(&super::CONFIG);
    }
}
