use cantrip_api::*;
use cantrip_mechanics::{creatures_with_defender_you_control, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Bird creature token with flying for each creature with defender you control." (CR 608.2h): counted as the
/// ability resolves, this creature too if it is still yours (the ruling).
fn a_bird_for_each_defender(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = creatures_with_defender_you_control(g, item.controller) as u32;
    tokens::create(g, item.controller, &tokens::BIRD, n)?;
    Ok(())
}

/// "Whenever another creature you control with defender enters" (CR 603.2, 603.6a): another creature of yours, with defender as it
/// is on entering.
fn another_creature_with_defender_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_creature_you_control_enters(q, me, event)?;
    matches!(fired.subject, Target::Object(id) if q.chars(id).keywords.has(Keyword::Defender)).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            a_bird_for_each_defender,
            "When this creature enters, create a 1/1 white Bird creature token with flying for each creature with defender you control.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_creature_with_defender_enters),
            tokens::create_birds::<1>,
            "Whenever another creature you control with defender enters, create a 1/1 white Bird creature token with flying.",
        ),
    ],
    ..oracle::WINGMANTLE_CHAPLAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
