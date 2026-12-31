use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "You may cast a creature spell from that player's graveyard this turn, and you may spend mana as though it were mana of any
/// color to cast that spell" (CR 601.3, 609.4b): the player dealt combat damage is the subject. Any card in that player's graveyard may be
/// cast as a creature spell this turn, for its costs and at its usual time, until one has been (`PlayGrant::among`): which one is not
/// chosen as this resolves.
fn may_cast_a_creature_from_that_players_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(whose) = item.subject else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(whose).into_iter().collect();
    let Some(&first) = cards.first() else { return Ok(()) };
    let terms = PlayGrant { spells: SpellsAllowed::Creature, any_color: true, ..PlayGrant::CAST };
    let grant = PlayGrant { expiry: Expiry::EndOfTurn, among: Some(Among::one(first)), ..terms };
    for card in cards {
        g.allow_play(card, item.controller, grant);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            may_cast_a_creature_from_that_players_graveyard,
            "Whenever equipped creature deals combat damage to a player, you may cast a creature spell from that player's graveyard this turn, and you may spend mana as though it were mana of any color to cast that spell.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.")],
    ..oracle::WHISPERSTEEL_DAGGER
};
