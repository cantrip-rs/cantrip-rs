use cantrip_api::*;
use cantrip_mechanics::{hand, soulshift, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a Spirit" (CR 701.21a, 205.3m): any permanent with the subtype, this one too, the creature type read through the
/// source's words (CR 612.2). Only a permanent its controller controls can be sacrificed, which the cost sees to.
fn spirit(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Spirit))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}").and(sacrifice(1, spirit)),
            hand::first_target_discards_a_card_you_choose,
            "{1}, Sacrifice a Spirit: Target opponent reveals their hand. You choose a card from it. That player discards that card. Activate only as a sorcery.",
        )
        .targets(&[targets::OPPONENT])
        .sorcery_speed(),
        soulshift::trigger::<4>("Soulshift 4"),
    ],
    ..oracle::HE_WHO_HUNGERS
};
