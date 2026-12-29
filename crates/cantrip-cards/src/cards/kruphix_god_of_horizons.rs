use cantrip_api::*;
use cantrip_mechanics::devotion;
use cantrip_oracle as oracle;

/// "If you would lose unspent mana, that mana becomes colorless instead" (CR 106.4, 614.1a): the controller's mana only.
fn your_unspent_mana_becomes_colorless(_: &dyn Query, asker: &Asker, player: PlayerId) -> Option<Mana> {
    (player == asker.controller).then_some(Mana::C)
}

pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ (1 << Color::Green as u8) | (1 << Color::Blue as u8) }, 7>(
        "As long as your devotion to green and blue is less than seven, Kruphix isn't a creature.",
    )],
    // "You have no maximum hand size." (CR 402.2.)
    play_rules: &[PlayRule::MaximumHandSize(None)],
    mana_lost_becomes: &[your_unspent_mana_becomes_colorless],
    ..oracle::KRUPHIX_GOD_OF_HORIZONS
};
