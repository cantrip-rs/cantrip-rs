use cantrip_api::*;
use cantrip_mechanics::effects::creatures_on_the_battlefield;
use cantrip_mechanics::haunt::{self, THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES};
use cantrip_oracle as oracle;

/// "Each other creature has base power and toughness 1/1 until end of turn" (CR 613.4b, 611.2c): every creature there is as this
/// resolves, whoever controls it, but this one; one that enters later is unaffected. In exile this card is no creature, so each
/// creature is another.
fn each_other_creature_has_base_1_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut creatures = creatures_on_the_battlefield(g);
    creatures.retain(|&id| id != item.object);
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::SetPt(1, 1), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        haunt::trigger("Haunt (When this creature dies, exile it haunting target creature.)"),
        triggered(THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES, each_other_creature_has_base_1_1, "When this creature enters or the creature it haunts dies, each other creature has base power and toughness 1/1 until end of turn."),
    ],
    ..oracle::GRAVEN_DOMINATOR
};
