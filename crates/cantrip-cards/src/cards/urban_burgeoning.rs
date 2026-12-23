use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Untap this land during each other player's untap step" (CR 502.3, 611.3a): the rule is true of the land this Aura is attached to.
fn enchanted_land(q: &dyn Query, asker: &Asker, object: ObjectId) -> bool {
    q.state().obj(asker.source).attached_to == Some(object)
}

pub static CARD: CardDef = CardDef {
    // "Enchant land" (CR 702.5a, 303.4a); the ability is the land's, so "other" is other than the land's
    // controller: the engine asks the rule of permanents the active player doesn't control.
    enchant: Some(targets::LAND),
    untap_in_others_untap_steps: &[enchanted_land],
    ..oracle::URBAN_BURGEONING
};
