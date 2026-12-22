use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Target tapped Merfolk or Kithkin creature" (CR 115.1, 205.3m): a creature on the battlefield with a Merfolk or Kithkin
/// subtype that is tapped. It must be tapped when chosen, and again as the ability resolves (CR 608.2b). The subtypes are
/// read as the ability's source's words, as Glyph of Destruction reads its Wall.
fn tapped_merfolk_or_kithkin_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let merfolk = q.words(asker.source).subtype(Subtype::Merfolk);
    let kithkin = q.words(asker.source).subtype(Subtype::Kithkin);
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.obj(id).tapped && (q.chars(id).has_subtype(merfolk) || q.chars(id).has_subtype(kithkin)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}"),
        prevention::all_to_target_this_turn,
        "{1}{W}: Prevent all damage that would be dealt to target tapped Merfolk or Kithkin creature this turn.",
    )
    .targets(&[target(tapped_merfolk_or_kithkin_creature)])],
    granted_preventions: &[prevention::ANY_DAMAGE
        .text("Prevent all damage that would be dealt to target tapped Merfolk or Kithkin creature this turn.")],
    ..oracle::WELLGABBER_APOTHECARY
};
