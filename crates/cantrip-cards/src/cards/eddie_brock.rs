use cantrip_api::*;
use cantrip_mechanics::triggers::{self, THIS_ENTERS};
use cantrip_mechanics::{effects, hand, history, select, targets};
use cantrip_oracle as oracle;

/// "Whenever Venom attacks, you may sacrifice another creature. If you do, draw X cards, then you may put a permanent card with
/// mana value X or less from your hand onto the battlefield, where X is the sacrificed creature's mana value." (CR 701.21a,
/// 608.2c, 608.2h, 202.3.) X is the mana value the creature last had on the battlefield; the hand is judged after the draw, a
/// card in a hand has no X in its cost (CR 202.3e), and a permanent card is any card that is not an instant or a sorcery (CR 110.4a).
fn sacrifice_draw_put(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(&sacrificed) = effects::may_sacrifice(g, you, item.object, select::another_creature_permanents(select::up_to(1)))?.objects().first() else {
        return Ok(());
    };
    g.end_sentence();
    let x = history::mana_value_of_sacrificed_permanent(g, sacrificed);
    g.draw(you, x);
    hand::may_put_onto_battlefield_judged(g, you, item.object, |g, c| targets::is_permanent_card(&g.chars(c)) && g.mana_value(c) <= x)?;
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        sacrifice_draw_put,
        "Whenever Venom attacks, you may sacrifice another creature. If you do, draw X cards, then you may put a permanent card with mana value X or less from your hand onto the battlefield, where X is the sacrificed creature's mana value.",
    )],
    ..oracle::VENOM_LETHAL_PROTECTOR
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::return_first_target_to_battlefield,
            "When Eddie Brock enters, return target creature card with mana value 1 or less from your graveyard to the battlefield.",
        )
        .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_1_OR_LESS_IN_YOUR_GRAVEYARD]),
        ability(cost("{3}{B}{R}{G}"), effects::transform_self, "{3}{B}{R}{G}: Transform Eddie Brock. Activate only as a sorcery.").sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::EDDIE_BROCK
};
