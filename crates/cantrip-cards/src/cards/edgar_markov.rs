use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// A 1/1 black Vampire creature token (CR 111.1, 111.4). Only Edgar Markov prints exactly this one (Sorin's has lifelink).
static VAMPIRE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Vampire)
};

/// "If Edgar is in the command zone or on the battlefield" (CR 603.4): an intervening "if", checked as the ability triggers and
/// as it resolves. A new object (CR 400.7) after leaving either zone is not Edgar, so the ability does nothing then.
fn edgar_in_command_zone_or_on_battlefield(q: &dyn Query, asker: &Asker) -> bool {
    is_live(q, asker.source) && (q.obj(asker.source).zone.is(ZoneKind::Command) || q.obj(asker.source).zone.is(ZoneKind::Battlefield))
}

/// "Create a 1/1 black Vampire creature token." (CR 111.1). Under the control of the ability's controller, who is Edgar's
/// owner when it triggered from the command zone (CR 113.6b).
fn create_a_vampire(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &VAMPIRE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::subtype_spell_you_cast::<{ lands::sub(Subtype::Vampire) }>)
                .functions_in(ZoneKinds::of(&[ZoneKind::Command, ZoneKind::Battlefield])),
            create_a_vampire,
            "Eminence — Whenever you cast another Vampire spell, if Edgar is in the command zone or on the battlefield, create a 1/1 black Vampire creature token.",
        )
        .condition(edgar_in_command_zone_or_on_battlefield),
        triggered(
            triggers::THIS_ATTACKS,
            effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>,
            "Whenever Edgar attacks, put a +1/+1 counter on each Vampire you control.",
        ),
    ],
    ..oracle::EDGAR_MARKOV
};

pub static EXTRA: &[&CardDef] = &[&VAMPIRE];
