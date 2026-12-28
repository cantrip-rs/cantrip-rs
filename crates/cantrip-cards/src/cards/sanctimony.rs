use cantrip_api::*;
use cantrip_mechanics::{effects::may_gain_1_life, mana::land_tapped_for_mana};
use cantrip_oracle as oracle;

/// "Whenever an opponent taps a Mountain for mana" (CR 603.2): a Mountain tapped for mana by a player other than this
/// enchantment's controller. The land is the one tapped, so the trigger is about it; the controller's own Mountains do not count.
fn when_opponent_taps_mountain(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let (land, player, _) = land_tapped_for_mana(q, event)?;
    let mountain = q.words(asker.source).subtype(Subtype::Mountain);
    if player == asker.controller || !q.chars(land).has_subtype(mountain) {
        return None;
    }
    Fired::about(Target::Object(land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TAPPED_FOR_MANA, when_opponent_taps_mountain),
        may_gain_1_life,
        "Whenever an opponent taps a Mountain for mana, you may gain 1 life.",
    )],
    ..oracle::SANCTIMONY
};
