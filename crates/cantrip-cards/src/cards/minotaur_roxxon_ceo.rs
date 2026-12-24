use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers::{self, Which}};
use cantrip_oracle as oracle;

/// "Whenever Minotaur, Roxxon CEO or another nontoken creature dies, you create a 2/1 black Villain creature token with menace." A
/// nontoken creature of any controller counts (CR 700.4, 603.10a): the trigger is Minotaur's own or another's, and the Villain is
/// made for Minotaur's controller ("you").
fn nontoken_creature_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, source, Which::ThisOrAnother, event, |q, old| !q.obj(old).token && q.chars(old).is(CardType::Creature))?;
    Fired::about(Target::Object(old))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, nontoken_creature_dies),
        tokens::create_villains::<1>,
        "Whenever Minotaur, Roxxon CEO or another nontoken creature dies, you create a 2/1 black Villain creature token with menace.",
    )],
    ..oracle::MINOTAUR_ROXXON_CEO
};

pub static EXTRA: &[&CardDef] = &[&tokens::VILLAIN_2_1_BLACK_MENACE];
