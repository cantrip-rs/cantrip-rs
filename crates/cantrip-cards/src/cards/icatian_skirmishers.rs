use cantrip_api::*;
use cantrip_mechanics::{combat::creatures_banded_with_gain, triggers::THIS_ATTACKS_SUBJECT};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, all creatures banded with it gain first strike until end of turn." (CR 608.2, 611.2a).
/// Its band is asked as it resolves, of its last-known information if it has left (CR 608.2h).
fn all_creatures_banded_gain_first(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(it) = item.subject.object() {
        creatures_banded_with_gain(g, item, it, Keyword::FirstStrike, |_, _| true);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS_SUBJECT,
            all_creatures_banded_gain_first,
            "Whenever this creature attacks, all creatures banded with it gain first strike until end of turn.",
        ),
    ],
    ..oracle::ICATIAN_SKIRMISHERS
};
