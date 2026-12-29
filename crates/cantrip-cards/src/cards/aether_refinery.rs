use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The X/X black Aetherborn creature token (CR 111.4); its size is given as it is created.
static AETHERBORN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(0),
    toughness: Some(0),
    ..token!(Aetherborn)
};

/// "If you would get one or more {E}" (CR 614.1a, 122.1): this permanent's controller would get energy counters, however many.
fn you_would_get_energy(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::PlayerCounters(c) if c.player == asker.controller && c.energy > 0)
}

/// "You get twice that many {E} instead": the energy counters alone, not what other counters the same effect gives.
fn twice_that_much_energy(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::PlayerCounters(c) = proposal {
        c.energy *= 2;
    }
}

/// "You get {E}, then you may pay one or more {E}. If you do, create an X/X black Aetherborn creature token, where X is the amount of
/// {E} paid this way." (CR 107.14, 111.1): paying none creates nothing.
fn get_energy_then_pay_for_an_aetherborn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_get_energy::<1>(g, item)?;
    g.end_sentence();
    let paid = effects::pay_any_energy(g, item)? as i32;
    if paid > 0 {
        tokens::create_sized(g, item.object, item.controller, &AETHERBORN, (paid, paid), 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::Counters, you_would_get_energy, twice_that_much_energy, "get twice that many {E} instead")],
    abilities: &[ability(
        TAP,
        get_energy_then_pay_for_an_aetherborn,
        "{T}: You get {E}, then you may pay one or more {E}. If you do, create an X/X black Aetherborn creature token, where X is the amount of {E} paid this way.",
    )],
    ..oracle::AETHER_REFINERY
};

pub static EXTRA: &[&CardDef] = &[&AETHERBORN];
