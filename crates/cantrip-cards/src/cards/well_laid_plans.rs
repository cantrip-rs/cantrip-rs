use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Prevent all damage that would be dealt to a creature by another creature if they share a color." (CR 615.1, 105.2): the
/// damage is dealt to a creature on the battlefield by a different creature, and the two have a color in common, the source's
/// read as a source of damage has them. A static ability's prevention also covers a source off the battlefield that is a creature
/// (CR 609.7c): one that has left it, a creature card or a creature spell. Damage from a noncreature source, or to a player, is
/// not named.
fn damage_between_creatures_sharing_a_color(q: &dyn Query, _: &Asker, d: &DamageEvent) -> bool {
    let Target::Object(to) = d.target else { return false };
    to != d.source
        && q.is_on_battlefield(to)
        && q.chars(to).is(CardType::Creature)
        && q.chars(d.source).is(CardType::Creature)
        && q.chars(to).colors.intersects(q.damage_source_chars(d.source).colors)
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents all damage that would be dealt to a creature by another creature that shares a color with it",
        applies: damage_between_creatures_sharing_a_color,
        amount: PreventionAmount::All,
        then: None,
    }],
    ..oracle::WELL_LAID_PLANS
};
