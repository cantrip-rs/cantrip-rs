use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When there are no creatures on the battlefield, sacrifice this enchantment." (CR 603.8).
fn no_creatures_on_the_battlefield(q: &dyn Query, _: &Asker) -> bool {
    !q.state().battlefield().iter().any(|&id| q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        state_triggered(
            no_creatures_on_the_battlefield,
            effects::sacrifice_self,
            "When there are no creatures on the battlefield, sacrifice this enchantment.",
        ),
        ability(
            cost("{2}"),
            effects::damage_first_target::<1>,
            "{2}: This enchantment deals 1 damage to target creature. Any player may activate this ability but only as a sorcery.",
        )
        .targets(&[targets::CREATURE])
        .any_player_may_activate()
        .sorcery_speed(),
    ],
    ..oracle::TASK_MAGE_ASSEMBLY
};
