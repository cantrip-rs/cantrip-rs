use cantrip_api::*;
use cantrip_mechanics::{effects, library::exile_top_card_play_this_turn, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 1/1 red Phyrexian Goblin creature token." (CR 603.6a).
/// "Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this
/// creature" (CR 700.4, 603.2), as Forgehammer Centurion prints it.
/// "Remove three oil counters from this creature: Exile the top card of your library. You may play that card this turn." (CR 118.3,
/// 602.2).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_phyrexian_goblins::<1>,
            "When this creature enters, create a 1/1 red Phyrexian Goblin creature token.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_types_you_control_dies::<{ triggers::types::CREATURE_OR_ARTIFACT }>),
            effects::counters_on_self::<{ CounterKind::Oil as usize }, 1>,
            "Whenever another creature or artifact you control is put into a graveyard from the battlefield, put an oil counter on this creature.",
        ),
        ability(
            remove_counters(CounterKind::Oil, 3),
            exile_top_card_play_this_turn,
            "Remove three oil counters from this creature: Exile the top card of your library. You may play that card this turn.",
        ),
    ],
    ..oracle::CHARFORGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOBLIN];
