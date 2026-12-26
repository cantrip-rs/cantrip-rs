use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "During your turn, creatures and planeswalkers you control" (CR 604.1, 611.3a): only while it is their controller's turn.
fn your_creatures_and_planeswalkers_during_your_turn(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let you = q.controller(source);
    you == q.state().turn.active && q.controller(affected) == you && (so_far.is(CardType::Creature) || so_far.is(CardType::Planeswalker))
}

/// "Return target creature card with mana value X from your graveyard to the battlefield. That creature is a Vampire in addition to its
/// other types." (CR 107.3a, 205.1b, 611.2a): for as long as it stays on the battlefield.
fn raise_as_a_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let vampire = g.words(item.object).subtype(Subtype::Vampire);
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    if g.is_on_battlefield(creature) {
        g.add_effect(item.object, creature, EffectKind::AddSubtype(vampire), Duration::Indefinite);
    }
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
