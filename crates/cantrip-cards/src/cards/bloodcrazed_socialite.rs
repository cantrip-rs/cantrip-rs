use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::triggers::{THIS_ATTACKS, THIS_ENTERS};
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "a Blood token" (CR 111.10g): a token with the subtype Blood, offered for the optional sacrifice below.
fn blood_token(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| q.obj(id).token && q.chars(id).has_subtype(Subtype::Blood))
}

const A_BLOOD_TOKEN: Selection = Selection::of(select::up_to(1), &[select::part(&(blood_token as SelectFn), 0, "")]).called("Blood token");

/// "Whenever this creature attacks, you may sacrifice a Blood token. If you do, it gets +2/+2 until end of turn." (CR 603.1,
/// 701.21a, 608.2d, 613.4c): the sacrifice is a choice made as the ability resolves and may be declined; the +2/+2 comes only if
/// a Blood token was actually sacrificed.
fn sacrifice_blood_for_plus_two_plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::may_sacrifice(g, item.controller, item.object, A_BLOOD_TOKEN)?.is_empty() {
        effects::this_gets::<2, 2>(g, item)?;
    }
    Ok(())
}

/// "When this creature enters, create a Blood token." (CR 603.6a, 111.10g)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, |g, item| tokens::create_blood(g, item.controller), "When this creature enters, create a Blood token."),
        triggered(
            THIS_ATTACKS,
            sacrifice_blood_for_plus_two_plus_two,
            "Whenever this creature attacks, you may sacrifice a Blood token. If you do, it gets +2/+2 until end of turn.",
        ),
    ],
    ..oracle::BLOODCRAZED_SOCIALITE
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
