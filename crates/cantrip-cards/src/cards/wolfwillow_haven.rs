use cantrip_api::*;
use cantrip_mechanics::mana::{enchanted_lands_controller_adds_green, enchanted_permanent_tapped_for_mana};
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    abilities: &[
        triggered(
            when(EventMask::TAPPED, enchanted_permanent_tapped_for_mana),
            enchanted_lands_controller_adds_green,
            "Whenever enchanted land is tapped for mana, its controller adds an additional {G}.",
        )
        .mana_ability(TriggeredMana::One(Mana::G)),
        ability(
            cost("{4}{G}").and(SACRIFICE_THIS),
            tokens::create_a_wolf,
            "{4}{G}, Sacrifice this Aura: Create a 2/2 green Wolf creature token. Activate only during your turn.",
        )
        .timing(Timing::OwnTurn),
    ],
    ..oracle::WOLFWILLOW_HAVEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
