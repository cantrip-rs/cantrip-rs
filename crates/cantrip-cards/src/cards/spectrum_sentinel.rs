use cantrip_api::*;
use cantrip_mechanics::{effects, protection, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nonbasic land an opponent controls enters" (CR 603.6a, 205.4c): a land without the basic supertype.
fn opponents_nonbasic_land_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::opponents_land_entering(q, me, event).filter(|&land| !q.chars(land).supertypes.basic).and(Fired::PLAIN)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, opponents_nonbasic_land_enters),
        effects::gain_one_life,
        "Whenever a nonbasic land an opponent controls enters, you gain 1 life.",
    )],
    statics: &[protection::from_multicolored("Protection from multicolored")],
    ..oracle::SPECTRUM_SENTINEL
};
