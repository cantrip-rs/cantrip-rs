use cantrip_api::*;
use cantrip_mechanics::triggers::is_historic;
use cantrip_mechanics::{history, tokens, top_of_library};
use cantrip_oracle as oracle;

fn historic(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    is_historic(q, card)
}

fn top_is_historic(q: &dyn Query, asker: &Asker) -> bool {
    top_of_library(q, asker.controller, 1).first().is_some_and(|&top| is_historic(q, top))
}

/// "Once each turn" (CR 601.3): a land play and a cast share the once.
fn not_yet_this_turn(q: &dyn Query, asker: &Asker) -> bool {
    !history::permission_used_this_turn(q, asker)
}

static TOP_HISTORIC: &[PlayRule] = &[PlayRule::LibraryTopSpells(historic, None), PlayRule::While(top_is_historic, &[PlayRule::LibraryTopLands])];

/// "When you do" (CR 603.11), linked to the permission: a land play or a cast this permanent's own permission allowed, no other from the top of the library.
fn you_play_one_this_way(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let by = match *event {
        Event::LandPlayed { player, granted_by, .. } if player == me.controller => granted_by.some(),
        Event::SpellCast { spell, .. } => q.history().cast_of(spell).filter(|cast| cast.player == me.controller).and_then(|cast| cast.granted_by()),
        _ => None,
    };
    by.filter(|grant| grant.object == me.source).and(Fired::PLAIN)
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::While(not_yet_this_turn, TOP_HISTORIC)],
    abilities: &[triggered(
        when_asked(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), you_play_one_this_way),
        tokens::create_a_food_token,
        "When you do, create a Food token.",
    )],
    ..oracle::THE_FOURTH_DOCTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
