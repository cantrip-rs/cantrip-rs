use cantrip_api::*;
use cantrip_mechanics::triggers::PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE;
use cantrip_mechanics::{effects, prevention, replacements};
use cantrip_oracle as oracle;

/// The 3/1 red Elemental Shaman creature token with haste it makes.
pub static ELEMENTAL_SHAMAN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Haste]),
    text: "Haste",
    ..token!(Elemental Shaman)
};

/// "If a spell you control would deal damage to an opponent" (CR 615.1, 112.1): the source is an object on the stack. The damage of a
/// permanent or of an ability is no spell's.
fn your_spells_damage_to_an_opponent(q: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    matches!(d.target, Target::Player(_))
        && q.obj(d.source).zone.is(ZoneKind::Stack)
        && replacements::damage_you_deal_to_an_opponent_or_their_permanent(q, asker, &Proposal::Damage(*d))
}

/// "Create a 3/1 red Elemental Shaman creature token with haste for each 1 damage prevented this way." (CR 615.5): what was really prevented.
fn a_shaman_for_each(_: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    vec![Together::CreateTokens { token: &ELEMENTAL_SHAMAN, player: asker.controller, count: prevention::prevented_this_way(damage) }]
}

pub static CARD: CardDef = CardDef {
    preventions: &[PreventionDef {
        hint: "prevents the damage, and creates a 3/1 Elemental Shaman for each 1 damage prevented",
        applies: your_spells_damage_to_an_opponent,
        amount: PreventionAmount::All,
        then: Some(a_shaman_for_each),
    }],
    abilities: &[triggered(
        PUT_INTO_A_GRAVEYARD_FROM_ANYWHERE,
        effects::shuffle_this_into_its_owners_library,
        "When Hostility is put into a graveyard from anywhere, shuffle it into its owner's library.",
    )],
    ..oracle::HOSTILITY
};

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_SHAMAN];
