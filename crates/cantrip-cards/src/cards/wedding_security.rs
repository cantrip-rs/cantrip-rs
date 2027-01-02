use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "you may sacrifice a Blood token" (CR 701.21a, 608.2d): the choice is made as the ability resolves and may be declined; the
/// Blood tokens offered are the tokens with the subtype Blood (CR 111.10g).
fn blood_token(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| q.obj(id).token && q.chars(id).has_subtype(Subtype::Blood))
}

const A_BLOOD_TOKEN: Selection = Selection::of(select::up_to(1), &[select::part(&(blood_token as SelectFn), 0, "")]).called("Blood token");

/// "Whenever this creature attacks, you may sacrifice a Blood token. If you do, put a +1/+1 counter on this creature and draw a card."
/// (CR 603.1, 608.2c): the counter and the card come only if a Blood token was actually sacrificed; the counter goes on only while
/// this creature is still the permanent that attacked (CR 400.7), the card is drawn whatever became of it.
fn sacrifice_blood_to_grow_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, A_BLOOD_TOKEN)?.is_empty() {
        effects::plus_one_counter_on_this_and_draw_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        sacrifice_blood_to_grow_and_draw,
        "Whenever this creature attacks, you may sacrifice a Blood token. If you do, put a +1/+1 counter on this creature and draw a card.",
    )],
    ..oracle::WEDDING_SECURITY
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
