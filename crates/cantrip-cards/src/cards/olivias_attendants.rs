use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage, create that many Blood tokens." (CR 603.2, 120.2, 111.10g): the damage amount is the
/// trigger's data, so one Blood token is made for each point this creature dealt, under the ability's controller, as one event.
/// What it deals at once, to several blockers say, is one trigger for the whole amount (CR 510.2).
fn create_that_many_blood(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::BLOOD, item.data[0], false)?;
    Ok(())
}

/// "Menace (This creature can't be blocked except by two or more creatures.)" (CR 702.111).
/// "{2}{R}: This creature deals 1 damage to any target." (CR 115.4, 120.3): the damage is dealt by this creature, so the
/// damage trigger above sees it.
pub static CARD: CardDef = CardDef {
    keywords: Keywords::of(&[Keyword::Menace]),
    abilities: &[
        triggered(when(EventMask::DAMAGE, triggers::this_deals_damage), create_that_many_blood, "Whenever this creature deals damage, create that many Blood tokens.")
            .sums_per_subject(),
        ability(cost("{2}{R}"), effects::damage_first_target::<1>, "{2}{R}: This creature deals 1 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::OLIVIAS_ATTENDANTS
};

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
