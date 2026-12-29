use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 0/1 green Plant creature token for each basic land you control" (CR 111.1, 608.2h): the basic lands its controller
/// controls as the ability resolves, not as it triggered, all the Plants created together; a nonbasic Bayou is not
/// counted, because the basic supertype is what counts, not the land type (CR 205.4a).
fn plant_for_each_basic_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let basics = g.permanents_of(item.controller).into_iter().filter(|&id| lands::is_basic_land_card(g, id)).count();
    tokens::create(g, item.controller, &tokens::PLANT, basics as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            plant_for_each_basic_land,
            "When Phylath enters, create a 0/1 green Plant creature token for each basic land you control.",
        ),
        triggered(
            triggers::LANDFALL,
            effects::plus_one_counters_on_target::<4>,
            "Landfall \u{2014} Whenever a land you control enters, put four +1/+1 counters on target Plant you control.",
        )
        .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Plant) }>)]),
    ],
    ..oracle::PHYLATH_WORLD_SCULPTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::PLANT];
