use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "It enters with a shield counter on it" (CR 122.1c, 707.9e), whatever it is a copy of.
const A_SHIELD_COUNTER: CountersIf = CountersIf { amount: 1, parts: &[(CounterKind::Shield, EnteringIs::Anything)] };

/// "You may have this creature enter as a copy of any creature on the battlefield, except it enters with a shield counter on it if you
/// control that creature" (CR 614.1c, 707.2, 707.9e): a choice, not a target (CR 608.2d). "You" is the player it enters under.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let candidates = copy::others_on_the_battlefield(g, entry, |c| c.is(CardType::Creature));
    let judge = |g: &mut dyn Game, entry: &Entering, copied: ObjectId, values: Copiable| {
        let yours = g.controller(copied) == entry.controller;
        (values, CopyAlso { counters: yours.then_some(A_SHIELD_COUNTER), ..CopyAlso::NONE })
    };
    copy::enter_as_copy_judging(g, entry, &candidates, judge, &copy::COPY_AS_ENTERS).map(|_| ())
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::UNDERCOVER_OPERATIVE };
