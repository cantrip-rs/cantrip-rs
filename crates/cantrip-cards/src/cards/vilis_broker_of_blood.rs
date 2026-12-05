use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you lose life, draw that many cards." (CR 119.3, 121.1): one trigger for each loss of life, the trigger's
/// `data[0]` being the life lost - paying life is losing it (CR 119.4), and damage dealt to you causes it (CR 120.3a).
fn draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, item.data[0])
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{B}").and(life(2)),
            effects::target_creature_gets::<-1, -1>,
            "{B}, Pay 2 life: Target creature gets -1/-1 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        triggered(triggers::YOU_LOSE_LIFE, draw_that_many, "Whenever you lose life, draw that many cards."),
    ],
    ..oracle::VILIS_BROKER_OF_BLOOD
};
