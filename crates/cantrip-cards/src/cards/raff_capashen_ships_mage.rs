use cantrip_api::*;
use cantrip_mechanics::triggers::is_historic_chars;
use cantrip_oracle as oracle;

/// "You may cast historic spells as though they had flash" (CR 700.6, 601.3b, 702.8a): its controller's artifact, legendary and
/// Saga spells, each judged as the spell that would be cast (CR 601.3e).
fn historic_spell_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && is_historic_chars(&q.chars(spell))
}

pub static CARD: CardDef = CardDef { flash_rules: &[historic_spell_you_cast], ..oracle::RAFF_CAPASHEN_SHIPS_MAGE };
