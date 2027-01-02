use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "you may exile target creature card from a graveyard. If you do, you gain 1 life" (CR 608.2d, 119.3): the card is exiled only if
/// the controller says yes as the ability resolves, and the life is gained only then (CR 608.2c).
fn may_exile_creature_card_from_a_graveyard_and_gain_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        g.exile(card);
        g.end_sentence();
        effects::gain_life(g, item, 1)?;
    }
    Ok(())
}

/// "Whenever this creature or another Warrior you control enters" (CR 603.1): the Warrior is this creature or any other Warrior its
/// controller has when it enters.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Warrior) }>),
        may_exile_creature_card_from_a_graveyard_and_gain_1_life,
        "Whenever this creature or another Warrior you control enters, you may exile target creature card from a graveyard. If you do, you gain 1 life.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::MARDU_WOE_REAPER
};
