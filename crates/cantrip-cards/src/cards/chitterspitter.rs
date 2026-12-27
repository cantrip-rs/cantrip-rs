use cantrip_api::*;
use cantrip_mechanics::{effects, lands, select, statics, tokens, triggers};
use cantrip_oracle as oracle;

fn a_token(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| q.obj(id).token)
}

const TOKEN: Part = select::part(&(a_token as SelectFn), 0, "");

/// "You may sacrifice a token. If you do, put an acorn counter on this artifact." (CR 608.2c-d, 701.21a): the token is chosen as
/// the ability resolves, and the counter follows only a sacrifice that happened.
fn may_sacrifice_a_token_for_a_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = Selection::of(select::up_to(1), &[TOKEN]).called("token");
    if effects::may_sacrifice(g, item.controller, item.object, rule)?.count() > 0 {
        g.end_sentence();
        g.add_counters(item.object, CounterKind::Acorn, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            may_sacrifice_a_token_for_a_counter,
            "At the beginning of your upkeep, you may sacrifice a token. If you do, put an acorn counter on this artifact.",
        ),
        ability(cost("{G}, {T}"), tokens::create_a_squirrel, "{G}, {T}: Create a 1/1 green Squirrel creature token."),
    ],
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_of_subtype::<{ lands::sub(Subtype::Squirrel) }>,
        statics::plus_pt_per_counter_on_this::<{ CounterKind::Acorn as usize }, 1, 1>,
        "Squirrels you control get +1/+1 for each acorn counter on this artifact.",
    )],
    ..oracle::CHITTERSPITTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SQUIRREL];
