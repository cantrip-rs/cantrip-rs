use cantrip_api::*;
use cantrip_mechanics::mana::{enchanted_lands_controller_adds_one_mana_of_any_color, enchanted_permanent_tapped_for_mana};
use cantrip_mechanics::{targets, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Enchant land" (CR 702.5a): on the battlefield the Aura is attached to a land of any controller. "When this Aura enters,
/// incubate 2" (CR 603.1, 608.2c, 701.53a): the Incubator goes to the Aura's controller, whichever land it enchants. "Whenever
/// enchanted land is tapped for mana, its controller adds an additional one mana of any color" is the mana ability of Buried
/// in the Garden (CR 605.1b, 605.4a), the same triggered mana ability on the same land.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[
        triggered(THIS_ENTERS, tokens::incubate_n::<2>, "When this Aura enters, incubate 2."),
        triggered(
            when(EventMask::TAPPED, enchanted_permanent_tapped_for_mana),
            enchanted_lands_controller_adds_one_mana_of_any_color,
            "Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any color.",
        )
        .mana_ability(TriggeredMana::OneOfAnyColor),
    ],
    ..oracle::BLIGHTED_BURGEONING
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
