use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Exile target instant or sorcery card from your graveyard. Creatures you control get +X/+0 until end of turn, where X is that
/// card's mana value. Whenever a creature you control deals combat damage to a player this turn, copy the exiled card." The
/// creatures are those you control as it resolves (CR 611.2c); the delayed ability (CR 603.7b) is about the card in exile, and
/// none if the card went elsewhere instead.
fn exile_pump_and_watch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    let x = g.mana_value(exiled) as i32;
    g.end_sentence();
    effects::pump_creatures_you_control(g, item, x, 0);
    g.end_sentence();
    if g.obj(exiled).zone.is(ZoneKind::Exile) {
        let this = g.card_id(&CARD);
        g.delayed_trigger(DelayedWhen::ThisTurn, item.object, item.controller, AbilityRef::delayed(this, 0), Target::Object(exiled));
    }
    Ok(())
}

/// "Copy the exiled card. You may cast the copy without paying its mana cost" (CR 707.12, 608.2g). A card that has since left
/// exile is a new object (CR 400.7), so there is nothing to copy (Isochron Scepter's ruling, 2020-08-07).
fn copy_the_exiled_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    if is_live(g, card) {
        copy::may_cast_a_copy_without_paying(g, item.controller, card)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD], exile_pump_and_watch),
    delayed: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        copy_the_exiled_card,
        "Whenever a creature you control deals combat damage to a player this turn, copy the exiled card. You may cast the copy without paying its mana cost.",
    )],
    ..oracle::SURGE_TO_VICTORY
};
