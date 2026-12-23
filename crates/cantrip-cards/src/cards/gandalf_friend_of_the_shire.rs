use cantrip_api::*;
use cantrip_mechanics::{effects, the_ring};
use cantrip_oracle as oracle;

/// "You may cast sorcery spells as though they had flash" (CR 307.5, 702.8a): its controller's, from wherever they may be cast.
fn sorcery_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).is(CardType::Sorcery)
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[sorcery_you_cast],
    abilities: &[triggered(
        the_ring::RING_TEMPTS_YOU_CHOOSING_ANOTHER,
        |g, item| effects::draw(g, item, 1),
        "Whenever the Ring tempts you, if you chose a creature other than Gandalf as your Ring-bearer, draw a card.",
    )],
    ..oracle::GANDALF_FRIEND_OF_THE_SHIRE
};
