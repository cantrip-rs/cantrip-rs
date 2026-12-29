use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice another creature, exile it. If that creature was a token, put a +1/+1 counter on this creature." (CR
/// 701.21a, 603.10a, 608.2c): the card it became in the graveyard is exiled with this permanent, if it is still there (CR
/// 400.7e); a token there has ceased to exist (CR 111.8), and whether it was one is as it was on the battlefield.
fn exile_it_and_count_a_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(left) = item.subject else { return Ok(()) };
    let was_token = g.obj(left).token;
    effects::exile_what_it_became_with_this(g, item)?;
    g.end_sentence();
    if was_token {
        effects::plus_one_counter_on_this(g, item)?;
    }
    Ok(())
}

/// "Return each card exiled with it to the battlefield under your control." (CR 607.2a, 110.2a): together, under the control of
/// this ability's controller, whoever owns them.
fn return_them_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = g.exiled_with(g.linked(item)).into_iter().map(|card| (card, item.controller)).collect();
    if !cards.is_empty() {
        g.put_all_onto_battlefield(&cards)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_SACRIFICE_ANOTHER_CREATURE,
            exile_it_and_count_a_token,
            "Whenever you sacrifice another creature, exile it. If that creature was a token, put a +1/+1 counter on this creature.",
        ),
        triggered(
            triggers::THIS_LEAVES,
            return_them_under_your_control,
            "When this creature leaves the battlefield, return each card exiled with it to the battlefield under your control.",
        ),
    ],
    ..oracle::PROWLING_GEISTCATCHER
};
