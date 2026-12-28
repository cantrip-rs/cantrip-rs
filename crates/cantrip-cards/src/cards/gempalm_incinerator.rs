use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, permanents_with_subtype_on_the_battlefield, targets, triggers};
use cantrip_oracle as oracle;

const DEAL: Question = Question::new(
    "DealDamage",
    "have it deal damage to target creature equal to the number of Goblins on the battlefield?",
    "",
    "Deal damage",
    "Don't deal damage",
);

/// "When you cycle this card, you may have it deal X damage to target creature, where X is the number of Goblins on the battlefield"
/// (CR 603.5, 608.2h): asked as it resolves; the Goblins counted are those on the battlefield then, of any controller. Gempalm
/// Incinerator is in the graveyard by then, so it is not counted. Declining or no legal creature changes nothing.
fn may_deal_damage_equal_to_goblins(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DEAL))? {
        return Ok(());
    }
    let goblin = g.words(item.object).subtype(Subtype::Goblin);
    let goblins = permanents_with_subtype_on_the_battlefield(g, goblin);
    damage_target(g, item, 0, goblins as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::cycling(mana("{1}{R}"), "Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            may_deal_damage_equal_to_goblins,
            "When you cycle this card, you may have it deal X damage to target creature, where X is the number of Goblins on the battlefield.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::GEMPALM_INCINERATOR
};
