use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;


pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::TAPPED, mana::you_tap_a_land_for_its_produced_types),
            mana::add_one_mana_of_any_type_that_land_produced,
            "Whenever you tap a land for mana, add one mana of any type that land produced.",
        )
        .mana_ability(TriggeredMana::OneOfProduced),
        triggered(
            // It adds no mana, so it is not a mana ability (CR 605.1b).
            when(EventMask::TAPPED_FOR_MANA, mana::an_opponent_taps_a_land_for_mana),
            effects::that_permanent_doesnt_untap_during_its_controllers_next_untap_step,
            "Whenever an opponent taps a land for mana, that land doesn't untap during its controller's next untap step.",
        ),
    ],
    ..oracle::VORINCLEX_VOICE_OF_HUNGER
};
