use cantrip_api::*;
use cantrip_mechanics::select::{set_part, LargestFn};
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Up to twice X target cards" (CR 107.3a, 115.1d, 601.2c): no more than twice the X announced, a rule of the targets together.
fn at_most_twice_x(_: &dyn Query, choice: &Choice, x: u32) -> Verdict {
    let most = 2 * x as usize;
    Verdict {
        complete: choice.selected.len() <= most,
        addable: cantrip_api::select::Bits::new(choice.candidates.len(), choice.selected.len() < most),
    }
}

fn largest_twice_x(_: &dyn Query, choice: &Choice, x: u32) -> Vec<ObjectId> {
    choice.candidates.iter().copied().take(2 * x as usize).collect()
}

/// "Target creature gets -X/-X until end of turn. You gain X life." (CR 608.2b-c): the one target illegal, nothing happens, the
/// life included.
fn shrink_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_x_times::<-1, -1>(g, item)?;
    g.end_sentence();
    effects::gain_life(g, item, item.x as i32)
}

static MODAL: ModalDef = modes(&[
    mode(shrink_and_gain, "Target creature gets -X/-X until end of turn. You gain X life.").targets(&[targets::CREATURE]),
    mode(effects::exile_targets, "Exile up to twice X target cards from graveyards.").targets(&[targets::CARD_IN_A_GRAVEYARD
        .between(0, TargetSpec::ANY_NUMBER)
        .together(set_part(
            &(at_most_twice_x as SelectFn),
            &(largest_twice_x as LargestFn),
            TargetSpec::COUNTED,
            "no more than twice X of them",
        ))]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::EREBOSS_INTERVENTION };
