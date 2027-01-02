use cantrip_api::*;
use cantrip_mechanics::select::{part, up_to, PERMANENT_CARD};
use cantrip_mechanics::{hand, triggers};
use cantrip_oracle as oracle;

/// "Historic" (CR 700.6): an artifact, a legendary card or a Saga.
fn historic(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| triggers::is_historic(q, card))
}

const HISTORIC_PERMANENT_CARD: Selection =
    Selection::of(up_to(1), &[PERMANENT_CARD, part(&(historic as SelectFn), 0, "")]).called("historic permanent");

/// "You may put a historic permanent card from your hand onto the battlefield." (CR 608.2d, 110.4a, 700.6)
fn may_put_a_historic_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::may_put_up_to_onto_battlefield(g, item.controller, item.object, HISTORIC_PERMANENT_CARD)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}, {T}"),
        may_put_a_historic_permanent,
        "{4}, {T}: You may put a historic permanent card from your hand onto the battlefield.",
    )],
    ..oracle::THRAN_TEMPORAL_GATEWAY
};
