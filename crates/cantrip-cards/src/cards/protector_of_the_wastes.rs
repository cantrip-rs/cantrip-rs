use cantrip_api::*;
use cantrip_mechanics::{effects, monstrosity, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Up to two target artifacts and/or enchantments controlled by different players" (CR 601.2c, 115.1d): none, one or two, chosen as the
/// ability is put on the stack.
const UP_TO_TWO_OF_DIFFERENT_PLAYERS: TargetSpec = targets::ARTIFACT_OR_ENCHANTMENT.between(0, 2).together(select::CONTROLLED_BY_DIFFERENT_PLAYERS);

const EXILE: &str = "When this creature enters or becomes monstrous, exile up to two target artifacts and/or enchantments controlled by different players.";
const MONSTROSITY: &str = "{4}{W}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS_OR_BECOMES_MONSTROUS, effects::exile_targets, EXILE).targets(&[UP_TO_TWO_OF_DIFFERENT_PLAYERS]),
        ability(cost("{4}{W}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
    ],
    ..oracle::PROTECTOR_OF_THE_WASTES
};
