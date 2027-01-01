use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "A permanent that shares a card type with the chosen card" (CR 205.2a): `chosen` is that card, as an `ObjectId`'s number.
fn shares_a_card_type(q: &dyn Query, choice: &Choice, chosen: u32) -> Verdict {
    Verdict::each(choice, |id| select::objects_share_a_card_type(q, &[ObjectId(chosen), id]))
}

/// "You may sacrifice a permanent that shares a card type with the chosen card. If you do, return the chosen card from your
/// graveyard to the battlefield and it gains 'If this permanent would leave the battlefield, exile it instead of putting it
/// anywhere else.'" (CR 701.21a, 118.12, 400.7, 613.1f): the replacement is an ability of the permanent returned.
fn may_sacrifice_to_return_the_chosen_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let rule = select::cards(select::up_to(1))
        .with(select::part(&(shares_a_card_type as SelectFn), card.0, "shares a card type with the chosen card"))
        .called("permanent");
    if effects::may_sacrifice(g, item.controller, item.object, rule)?.is_empty() {
        return Ok(());
    }
    g.end_sentence();
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if g.is_on_battlefield(returned) {
        let ability = EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0));
        g.add_effect(item.object, returned, ability, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        may_sacrifice_to_return_the_chosen_card,
        "At the beginning of your end step, choose target permanent card in your graveyard. You may sacrifice a permanent that shares a card type with the chosen card. If you do, return the chosen card from your graveyard to the battlefield and it gains \"If this permanent would leave the battlefield, exile it instead of putting it anywhere else.\"",
    )
    .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[AbilityDef::ExileOnLeave(ExileOnLeaveDef { text: "If this permanent would leave the battlefield, exile it instead of putting it anywhere else." })],
    ..oracle::SPIRIT_SISTERS_CALL
};
