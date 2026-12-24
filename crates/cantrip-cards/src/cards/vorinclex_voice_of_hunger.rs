use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Whenever an opponent taps a land for mana" (CR 106.12): a land tapped for mana by a player who is an opponent of this
/// creature's controller and still in the game. About the land; the ability adds no mana, so it is not a mana ability.
fn an_opponent_taps_a_land_for_mana(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let (land, player, _) = mana::land_tapped_for_mana(q, event)?;
    if q.state().opponents(q.controller(source)).any(|o| o == player) { Fired::about(Target::Object(land)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::TAPPED, mana::you_tap_a_land_for_its_produced_types),
            mana::add_one_mana_of_any_type_that_land_produced,
            "Whenever you tap a land for mana, add one mana of any type that land produced.",
        )
        .mana_ability(TriggeredMana::OneOfProduced),
        triggered(
            when(EventMask::TAPPED_FOR_MANA, an_opponent_taps_a_land_for_mana),
            effects::that_permanent_doesnt_untap_during_its_controllers_next_untap_step,
            "Whenever an opponent taps a land for mana, that land doesn't untap during its controller's next untap step.",
        ),
    ],
    ..oracle::VORINCLEX_VOICE_OF_HUNGER
};
