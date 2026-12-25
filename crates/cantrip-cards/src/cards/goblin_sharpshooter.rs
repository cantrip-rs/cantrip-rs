use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature dies, untap this creature" (CR 603.2, 700.4, 701.26b): any creature's death, its own included, untaps it
/// as the trigger resolves, with no choice.
/// "{T}: This creature deals 1 damage to any target" (CR 602.1, 115.4): the tap is a cost, and the target is chosen as it is put
/// on the stack.
pub static CARD: CardDef = CardDef {
    // "This creature doesn't untap during your untap step." (CR 502.3)
    keywords: Keywords::of(&[Keyword::DoesNotUntap]),
    abilities: &[
        triggered(triggers::CREATURE_DIES, effects::untap_self, "Whenever a creature dies, untap this creature."),
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::GOBLIN_SHARPSHOOTER
};
