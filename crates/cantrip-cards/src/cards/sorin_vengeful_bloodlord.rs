use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "During your turn, creatures and planeswalkers you control" (CR 604.1, 611.3a): only while it is their controller's turn.
fn your_creatures_and_planeswalkers_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let you = q.controller(source);
    you == q.state().turn.active && q.controller(affected) == you && (so_far.is(CardType::Creature) || so_far.is(CardType::Planeswalker))
}

/// "That creature is a Vampire in addition to its other types" (CR 205.1b): what it enters as (CR 611.2e, 614.12), for as long as it stays
/// on the battlefield (CR 611.2a).
static AS_A_VAMPIRE_TOO: EntersAs = EntersAs { subtypes: &[Subtype::Vampire], ..EntersAs::NONE };

/// "Return target creature card with mana value X from your graveyard to the battlefield. That creature is a Vampire in addition to its
/// other types." (CR 107.3a, 202.3e)
fn raise_as_a_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    g.put_onto_battlefield_as(card, item.controller, item, &AS_A_VAMPIRE_TOO)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_and_planeswalkers_during_your_turn,
        statics::have_lifelink,
        "During your turn, creatures and planeswalkers you control have lifelink.",
    )],
    abilities: &[
        ability(loyalty(2), effects::damage_first_target::<1>, "+2: Sorin deals 1 damage to target player or planeswalker.")
            .targets(&[targets::PLAYER_OR_PLANESWALKER]),
        ability(
            loyalty_minus_x(),
            raise_as_a_vampire,
            "\u{2212}X: Return target creature card with mana value X from your graveyard to the battlefield. That creature is a Vampire in addition to its other types.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD_WITH_MANA_VALUE_X])
        .targets_after_x(),
    ],
    ..oracle::SORIN_VENGEFUL_BLOODLORD
};
