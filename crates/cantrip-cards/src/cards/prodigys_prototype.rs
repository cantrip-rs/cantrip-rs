use cantrip_api::*;
use cantrip_mechanics::{crew::crew, tokens, tokens::PILOT};
use cantrip_oracle as oracle;

/// "Whenever one or more Vehicles you control attack" (CR 508.1m, 603.2c): one declaration of attackers with a Vehicle of the
/// ability's controller among them is one trigger, however many Vehicles.
fn one_or_more_vehicles_you_control_attack(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { .. }
            if q.state().attackers.iter().any(|a| q.controller(a.id) == me.controller && q.chars(a.id).has_subtype(Subtype::Vehicle)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

fn create_a_pilot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PILOT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKERS_DECLARED, one_or_more_vehicles_you_control_attack),
            create_a_pilot,
            "Whenever one or more Vehicles you control attack, create a 1/1 colorless Pilot creature token with \"This token crews Vehicles as though its power were 2 greater.\"",
        ),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::PRODIGYS_PROTOTYPE
};

pub static EXTRA: &[&CardDef] = &[&PILOT];
