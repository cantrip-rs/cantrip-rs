use cantrip_api::*;
use cantrip_mechanics::library::exile_top_card_play_this_turn;
use cantrip_mechanics::lands;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_nontoken_of_subtype_you_control_dies::<{ lands::sub(Subtype::Vampire) }>),
            tokens::create_a_treasure,
            "Whenever this creature or another nontoken Vampire you control dies, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
        ),
        ability(
            cost("{R}").and(sacrifice(2, filters::artifact)),
            exile_top_card_play_this_turn,
            "{R}, Sacrifice two artifacts: Exile the top card of your library. You may play that card this turn.",
        ),
    ],
    ..oracle::SCION_OF_OPULENCE
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
