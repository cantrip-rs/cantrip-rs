use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers::yours_counters_a_spell, untapped_subtype_you_control};
use cantrip_oracle as oracle;

const CREATE_A_MERFOLK: Question = Question::new("CreateToken", "create a 1/1 blue Merfolk creature token?", "", "Create a Merfolk", "Don't create a token");

/// "You may create a 1/1 blue Merfolk creature token." (CR 608.2d)
fn may_create_a_merfolk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&CREATE_A_MERFOLK))? {
        tokens::create(g, item.controller, &tokens::MERFOLK, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::COUNTERED, yours_counters_a_spell),
            may_create_a_merfolk,
            "Whenever a spell or ability you control counters a spell, you may create a 1/1 blue Merfolk creature token.",
        ),
        ability(
            tap_untapped(7, untapped_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>),
            effects::counter_first_target,
            "Tap seven untapped Merfolk you control: Counter target spell.",
        )
        .targets(&[targets::SPELL]),
    ],
    ..oracle::LULLMAGE_MENTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::MERFOLK];
