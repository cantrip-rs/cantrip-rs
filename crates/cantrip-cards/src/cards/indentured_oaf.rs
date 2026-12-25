use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Prevent all damage that this creature would deal to red creatures" (CR 615.1, 604.1): damage from this creature, combat or not, to
/// a creature, whoever controls it, that is red (or both red and another color, CR 105.2b) as the damage would be dealt. The color is
/// read as this creature's text has it now (CR 612.2).
fn by_this_to_a_red_creature(q: &dyn Query, asker: &Asker, damage: &DamageEvent) -> bool {
    let red = q.words(asker.source).color(Color::Red);
    damage.source == asker.source
        && matches!(damage.target, Target::Object(id) if q.chars(id).is(CardType::Creature) && q.chars(id).colors.has(red))
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that Indentured Oaf would deal to red creatures",
        applies: by_this_to_a_red_creature,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::INDENTURED_OAF
};
