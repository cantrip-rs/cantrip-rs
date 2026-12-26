use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any creature on the battlefield, except it enters with X additional +1/+1 counters on
/// it" (CR 614.1c, 707.2, 707.5): X is the value chosen as it was cast, 0 if it wasn't (CR 107.3m; "whatever value was chosen for X while
/// casting Altered Ego", its ruling). The counters are part of the copy effect: it enters with none if it copies nothing, or if another copy
/// effect is applied after this one (CR 707.9e, 616.1c). An X in the text it copies is 0, as for any copy (CR 107.3j, `Entering::x`; "that X
/// is considered to be 0", its ruling; "if another permanent enters as a copy of a creature with ravenous, it will not enter with any
/// counters from the ravenous ability", Jacked Rabbit's): with X 2, a copy of Walking Ballista enters with two counters.
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let candidates = copy::others_on_the_battlefield(g, entry, |c| c.is(CardType::Creature));
    let x = CountersIf { amount: entry.x as i32, parts: &[(CounterKind::PlusOne, EnteringIs::Anything)] };
    let also = CopyAlso { counters: Some(x), ..CopyAlso::NONE };
    copy::enter_as_copy_and(g, entry, &candidates, |_, copy| copy, also, &copy::COPY_AS_ENTERS)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::ALTERED_EGO };
