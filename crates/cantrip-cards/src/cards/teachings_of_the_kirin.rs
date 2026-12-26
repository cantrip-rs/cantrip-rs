use cantrip_api::*;
use cantrip_mechanics::{effects, exile_target, exile_this_then_return_it_transformed, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Mill three cards. Create a 1/1 colorless Spirit creature token." (CR 701.17a, 608.2c): in that order, a short library milling what
/// it has.
fn mill_three_and_create_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, 3);
    tokens::create_a_colorless_spirit(g, item)
}

/// "Target noncreature card from a graveyard" (CR 115.1, 205.2a): a card of any graveyard without the card type creature, a land
/// among them.
fn noncreature_card_in_a_graveyard(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if {
        let card = q.obj(id);
        card.zone.is(ZoneKind::Graveyard) && card.is_card() && card.became.is_none() && !q.chars(id).is(CardType::Creature)
    })
}

/// "Exile target [card] from a graveyard. When you do, ..." (CR 603.12): the reflexive ability at `REFLEXIVE` of the back face's
/// `delayed` ones triggers as the card is exiled. With its one target gone the ability doesn't resolve at all (CR 608.2b).
fn exile_it_and_when_you_do<const REFLEXIVE: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target(g, item, 0);
    let this = g.card_id(&BACK);
    g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, REFLEXIVE), Target::None);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(exile_it_and_when_you_do::<0>, "Exile target creature card from a graveyard. When you do, create a 1/1 colorless Spirit creature token.")
        .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD]),
    mode(exile_it_and_when_you_do::<1>, "Exile target noncreature card from a graveyard. When you do, put a +1/+1 counter on target creature you control.")
        .targets(&[target(noncreature_card_in_a_graveyard)]),
]);

pub static BACK: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ATTACKS,
        &MODAL,
        "Whenever this creature attacks, choose one \u{2014} Exile target creature card from a graveyard. When you do, create a 1/1 colorless Spirit creature token; or exile target noncreature card from a graveyard. When you do, put a +1/+1 counter on target creature you control.",
    )],
    delayed: &[
        delayed_trigger(tokens::create_a_colorless_spirit, "When you do, create a 1/1 colorless Spirit creature token."),
        delayed_trigger(effects::plus_one_counter_on_target, "When you do, put a +1/+1 counter on target creature you control.").targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::KIRIN_TOUCHED_OROCHI
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, mill_three_and_create_a_spirit, "I \u{2014} Mill three cards. Create a 1/1 colorless Spirit creature token."),
        chapter(2, effects::plus_one_counter_on_target, "II \u{2014} Put a +1/+1 counter on target creature you control.").targets(&[targets::CREATURE_YOU_CONTROL]),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::TEACHINGS_OF_THE_KIRIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIRIT_1_1_COLORLESS];
