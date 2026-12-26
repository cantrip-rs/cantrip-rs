use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, statics};
use cantrip_oracle as oracle;

/// "Creatures you don't control get -2/-0 until your next turn" (CR 611.2a, 611.2c): the creatures on the battlefield as the
/// ability resolves, and none that enters later (the 2022-02-18 ruling), whoever among the other players controls them.
fn weaken_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others = |id: &ObjectId| g.controller(*id) != item.controller && g.chars(*id).is(CardType::Creature);
    let creatures: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(others).collect();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::Pump(-2, 0), Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

/// "If you have one or fewer cards in hand, draw four cards. Otherwise, scry 2, then draw two cards." (CR 608.2c, 701.22): the hand
/// is counted once, as the ability resolves.
fn draw_four_or_scry_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.state().zone(Zone::hand(item.controller)).len() <= 1 {
        effects::draw(g, item, 4)
    } else {
        effects::scry(g, item, 2)?;
        effects::draw(g, item, 2)
    }
}

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, statics::itself, statics::plus_one_plus_one_per_card_in_your_hand, "This creature gets +1/+1 for each card in your hand.")],
    ..oracle::VISION_OF_THE_UNSPEAKABLE
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, weaken_the_others, "I \u{2014} Creatures you don't control get -2/-0 until your next turn."),
        chapter(
            2,
            draw_four_or_scry_and_draw,
            "II \u{2014} If you have one or fewer cards in hand, draw four cards. Otherwise, scry 2, then draw two cards.",
        ),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::BEHOLD_THE_UNSPEAKABLE
};
