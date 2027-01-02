use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{cast_from_your_graveyard, statics::plus_pt, triggers};
use cantrip_oracle as oracle;

/// "You may cast a creature spell from that player's graveyard this turn" (CR 601.3, 611.2a): the player dealt the damage is the
/// subject. It chooses no card (the ruling): the permission is for one creature spell cast later this turn, so a card put into that
/// graveyard afterwards counts, and it does not end if the Dagger leaves (`CardDef::lasting_ways`, `once`).
fn may_cast_a_creature_from_that_players_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(whose) = item.subject else { return Ok(()) };
    g.give_a_way_from_graveyard_this_turn(item, item.controller, 0, true, whose);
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
    lasting_ways: &[GrantedWay {
        text: "You may cast a creature spell from that player's graveyard this turn, and you may spend mana as though it were mana of any color to cast that spell.",
        cost: cast_from_your_graveyard::card_of_type::<{ CardType::Creature as u8 }>,
        any_graveyard: true,
        any_color: true,
        permission: true,
        ..GrantedWay::CAST
    }],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.")],
    ..oracle::WHISPERSTEEL_DAGGER
};
