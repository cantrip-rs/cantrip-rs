use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, untapped_subtype_you_control};
use cantrip_oracle as oracle;

const CREATE_A_MERFOLK: Question = Question::new("CreateToken", "create a 1/1 blue Merfolk creature token?", "", "Create a Merfolk", "Don't create a token");

/// "Whenever a spell or ability you control counters a spell" (CR 701.6a, 603.2): the spell or ability whose instructions are being
/// carried out as the spell is countered (`Query::instructing`) is yours, a ward trigger's included. A countered ability is no
/// countered spell, and each spell countered triggers it on its own (CR 603.2c).
fn yours_counters_a_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Countered { spell } = event else { return None };
    if q.instructing().is_some_and(|item| item.controller == me.controller) { Fired::about(Target::Object(*spell)) } else { None }
}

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
