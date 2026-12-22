use cantrip_api::*;
use cantrip_mechanics::triggers::{DEALS_COMBAT_DAMAGE_TO_PLAYER, DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_mechanics::{discard_chosen, effects};
use cantrip_oracle as oracle;

/// Grants each creature this turn the card's delayed ability `0`, the "Whenever this creature deals combat damage to a player"
/// trigger, and the keyword: the creatures controlled as it resolves, and no creature that enters later (CR 611.2c, 613.1f).
fn grant_to_creatures_you_control(g: &mut dyn Game, item: &StackItem, keyword: Keyword) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            effects::gain_until_end_of_turn(g, item.object, creature, keyword);
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
        Ok(())
    })
}

/// "Until end of turn, creatures you control gain trample and 'Whenever this creature deals combat damage to a player, draw a
/// card.'" (CR 611.2c, 702.19).
fn driven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    grant_to_creatures_you_control(g, item, Keyword::Trample)
}

/// "Whenever this creature deals combat damage to a player, draw a card." (CR 510.2, 121.1): the creature's controller draws.
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static DRIVEN: CardDef = CardDef {
    spell: spell(&[], driven),
    delayed: &[triggered(DEALS_COMBAT_DAMAGE_TO_PLAYER, draw_a_card, "Whenever this creature deals combat damage to a player, draw a card.")],
    ..oracle::DRIVEN
};

/// "Until end of turn, creatures you control gain menace and 'Whenever this creature deals combat damage to a player, that player
/// discards a card.'" (CR 611.2c, 702.111). Aftermath (CR 702.127): cast only from a graveyard, then exiled.
fn despair(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    grant_to_creatures_you_control(g, item, Keyword::Menace)
}

/// "That player discards a card." (CR 701.9a): the player the creature dealt combat damage to chooses and discards one card.
fn that_player_discards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        discard_chosen(g, player, item.object, 1)?;
    }
    Ok(())
}

pub static DESPAIR: CardDef = CardDef {
    spell: spell(&[], despair),
    delayed: &[triggered(DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, that_player_discards, "Whenever this creature deals combat damage to a player, that player discards a card.")],
    ..oracle::DESPAIR
};

pub static CARD: CardDef = CardDef {
    split: Some((&DRIVEN, &DESPAIR)),
    ..oracle::DRIVEN_DESPAIR
};

pub static EXTRA: &[&CardDef] = &[&DRIVEN, &DESPAIR];
