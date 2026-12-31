use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "When this creature enters, create two Blood tokens." (CR 603.2, 111.10g): both tokens are made together as the trigger
/// resolves, under the ability's controller, as one event.
fn create_two_blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::BLOOD, 2, false)?;
    Ok(())
}

/// "Menace (This creature can't be blocked except by two or more creatures.)" (CR 702.111).
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Menace]),
    abilities: &[triggered(THIS_ENTERS, create_two_blood, "When this creature enters, create two Blood tokens.")],
    ..oracle::FALKENRATH_CELEBRANTS
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
