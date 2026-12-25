use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You may cast green creature spells as though they had flash" (CR 601.3b): its controller's creature spells that are green
/// (CR 105.2), judged as the spell is cast, from whatever zone they are cast from.
fn green_creature_you_cast(q: &dyn Query, asker: &Asker, spell: ObjectId, caster: PlayerId) -> bool {
    let chars = q.chars(spell);
    caster == asker.controller && chars.is(CardType::Creature) && chars.colors.has(q.words(asker.source).color(Color::Green))
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[green_creature_you_cast],
    ..oracle::YEVA_NATURES_HERALD
};
