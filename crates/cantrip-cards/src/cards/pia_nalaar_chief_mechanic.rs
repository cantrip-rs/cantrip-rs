use cantrip_api::*;
use cantrip_mechanics::{crew, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The X/X colorless Vehicle artifact token named Nalaar Aetherjet with flying and crew 2 (CR 111.4, 301.7); its size is given as it is
/// created.
static NALAAR_AETHERJET: CardDef = CardDef {
    name: "Nalaar Aetherjet",
    has_cost: false,
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Artifact]),
    subtypes: SubtypeSet::of(&[Subtype::Vehicle]),
    power: Some(0),
    toughness: Some(0),
    keywords: Keywords::of(&[Keyword::Flying]),
    abilities: &[crew::crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)")],
    text: "Flying\nCrew 2",
    ..CardDef::BLANK
};

/// "You may pay one or more {E}. If you do, create an X/X colorless Vehicle artifact token named Nalaar Aetherjet with flying and crew 2,
/// where X is the amount of {E} paid this way." (CR 107.14, 111.1): paying none creates nothing.
fn may_pay_for_an_aetherjet(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let paid = effects::pay_any_energy(g, item)? as i32;
    if paid > 0 {
        tokens::create_sized(g, item.object, item.controller, &NALAAR_AETHERJET, (paid, paid), 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::artifact_creature_you_control_deals_combat_damage_to_player),
            effects::you_get_energy::<2>,
            "Whenever one or more artifact creatures you control deal combat damage to a player, you get {E}{E} (two energy counters).",
        )
        .sums_per_subject(),
        triggered(
            triggers::YOUR_END_STEP,
            may_pay_for_an_aetherjet,
            "At the beginning of your end step, you may pay one or more {E}. If you do, create an X/X colorless Vehicle artifact token named Nalaar Aetherjet with flying and crew 2, where X is the amount of {E} paid this way.",
        ),
    ],
    ..oracle::PIA_NALAAR_CHIEF_MECHANIC
};

pub static EXTRA: &[&CardDef] = &[&NALAAR_AETHERJET];
