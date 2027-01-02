use cantrip_api::*;
use cantrip_mechanics::{convoke, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 red Human creature token if this is the first time this ability has resolved this turn. If it's the second time, create
/// a 1/1 blue Spirit creature token with flying. If it's the third time, create a 4/4 white Angel creature token with flying." (CR
/// 608.2n): a countered one did not resolve, and a fourth makes nothing.
fn create_by_resolution(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    match g.history().resolutions(item) {
        0 => tokens::create(g, item.controller, &tokens::HUMAN_1_1_RED, 1).map(drop),
        1 => tokens::create_sized(g, item.object, item.controller, &tokens::BLUE_FLYING_SPIRIT, (1, 1), 1).map(drop),
        2 => tokens::create_a_white_flying_angel(g, item),
        _ => Ok(()),
    }
}

/// "Whenever you cast a spell that has convoke" (CR 702.51a, 601.2i): whether or not a creature was tapped for it (the ruling).
fn you_cast_a_spell_that_has_convoke(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && convoke::spell_has_convoke(q, *spell, *player) => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_BECOMES_TAPPED,
            create_by_resolution,
            "Whenever Saint Traft and Rem Karolus becomes tapped, create a 1/1 red Human creature token if this is the first time this ability has resolved this turn. If it's the second time, create a 1/1 blue Spirit creature token with flying. If it's the third time, create a 4/4 white Angel creature token with flying.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_spell_that_has_convoke),
            effects::untap_self,
            "Whenever you cast a spell that has convoke, untap Saint Traft and Rem Karolus.",
        ),
    ],
    ..oracle::SAINT_TRAFT_AND_REM_KAROLUS
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_1_1_RED, &tokens::BLUE_FLYING_SPIRIT, &tokens::WHITE_FLYING_ANGEL];
