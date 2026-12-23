use cantrip_api::*;
use cantrip_mechanics::library::exile_top_face_down_may_look_and_play;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, exile the top card of that player's library face down. You may look at
/// and play that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that
/// spell" (CR 406.3, 601.3, 305.1, 609.4b). The damaged player is the trigger's subject. The granted ability's controller is the
/// creature's controller, who may look at and play the card. Nothing happens if that player's library is empty.
fn exile_top_card_of_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let grant = PlayGrant { lands: true, any_color: true, ..PlayGrant::CAST };
    exile_top_face_down_may_look_and_play(g, player, 1, item.controller, grant);
    Ok(())
}

/// "Until end of turn, creatures you control gain menace and [the granted trigger]" (CR 611.2a, 702.111): each creature you control
/// as the spell resolves gets menace and delayed ability 0 until end of turn, as one instruction (CR 608.2c). A creature that enters
/// later does not get them.
fn creatures_gain_menace_and_the_trigger(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for creature in creatures {
            effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Menace);
            g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], creatures_gain_menace_and_the_trigger),
    // The granted ability (the card's delayed ability 0): the creature it is on exiles the top card of the player it damaged.
    delayed: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        exile_top_card_of_that_player,
        "Whenever this creature deals combat damage to a player, exile the top card of that player's library face down. You may look at and play that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell.",
    )],
    ..oracle::PREDATORS_HOUR
};
