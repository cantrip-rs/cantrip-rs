use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_END_STEP;
use cantrip_mechanics::{effects, exile_target, targets, tokens};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "ExileCreatureCard",
    "exile the target creature card from a graveyard?",
    "If you do, you create a 1/1 white Spirit creature token with flying",
    "Exile it",
    "Don't",
);

/// "At the beginning of your end step, you may exile target creature card from a graveyard. If you do, create a 1/1 white
/// Spirit creature token with flying. Put a +1/+1 counter on it if the exiled card's mana value is 4 or greater." (CR 603.1,
/// 603.5, 608.2b): the may is asked on resolution (CR 603.5); declining or a target gone as the ability resolves creates
/// nothing (CR 608.2b). The mana value is read while the card is still in the graveyard, so the counter follows the exiled
/// card's printed mana value (CR 202.3).
fn may_exile_creature_card_and_make_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let mana_value = g.mana_value(card);
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    if !exile_target(g, item, 0) {
        return Ok(());
    }
    let spirits = tokens::create(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 1)?;
    if mana_value >= 4 {
        for spirit in spirits {
            g.add_counters(spirit, CounterKind::PlusOne, 1);
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_END_STEP,
        may_exile_creature_card_and_make_a_spirit,
        "At the beginning of your end step, you may exile target creature card from a graveyard. If you do, create a 1/1 white Spirit creature token with flying. Put a +1/+1 counter on it if the exiled card's mana value is 4 or greater.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::SUMMONERS_SENDING
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
