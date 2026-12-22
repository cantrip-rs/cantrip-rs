use cantrip_api::*;
use cantrip_mechanics::triggers::{ATTACHED_CREATURE_ATTACKS_SUBJECT, THIS_ENTERS_OR_ATTACKS};
use cantrip_mechanics::{pump, targets};
use cantrip_oracle as oracle;

/// "Create a white Aura enchantment token named Contract attached to target creature an opponent controls." (CR 111.1, 303.4i):
/// the token is under the ability's controller, and is not created if it could not enchant the creature.
fn create_a_contract(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let contract = g.card_id(&CONTRACT);
    g.create_token_attached(contract, item.controller, creature)?;
    Ok(())
}

/// "It gets +2/+0 until end of turn if it's attacking one of your opponents. Otherwise, its controller loses 2 life." "You" is
/// Contract's controller. A creature attacking you, a planeswalker or a battle, or removed from combat, is attacking no opponent
/// (CR 506.4c); one that has left the battlefield is judged as it last was there (CR 608.2h), and so is who controls it.
fn pump_if_attacking_an_opponent_else_lose_2(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let attacker = g.state().attackers.iter().find(|a| a.id == creature);
    let attacked = attacker.map_or_else(|| g.attacked_as_it_left(creature), |a| a.target);
    if g.state().opponents(item.controller).any(|opponent| attacked == Target::Player(opponent)) {
        pump(g, item.object, creature, 2, 0);
    } else {
        g.lose_life(g.controller(creature), 2);
    }
    Ok(())
}

pub static CONTRACT: CardDef = CardDef {
    name: "Contract",
    has_cost: false,
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        ATTACHED_CREATURE_ATTACKS_SUBJECT,
        pump_if_attacking_an_opponent_else_lose_2,
        "Whenever enchanted creature attacks, it gets +2/+0 until end of turn if it's attacking one of your opponents. Otherwise, its controller loses 2 life.",
    )],
    text: "Enchant creature\nWhenever enchanted creature attacks, it gets +2/+0 until end of turn if it's attacking one of your opponents. Otherwise, its controller loses 2 life.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_ATTACKS,
        create_a_contract,
        "Whenever Scriv enters or attacks, create a white Aura enchantment token named Contract attached to target creature an opponent controls. The token has enchant creature and \"Whenever enchanted creature attacks, it gets +2/+0 until end of turn if it's attacking one of your opponents. Otherwise, its controller loses 2 life.\"",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::SCRIV_THE_OBLIGATOR
};

pub static EXTRA: &[&CardDef] = &[&CONTRACT];
