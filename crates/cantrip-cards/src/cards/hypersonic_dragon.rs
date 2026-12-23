use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may cast sorcery spells as though they had flash" (CR 601.3b): its controller's sorcery spells, from whatever zone
/// they are cast from.
fn sorcery_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(spell).is(CardType::Sorcery)
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[sorcery_you_cast],
    ..oracle::HYPERSONIC_DRAGON
};
