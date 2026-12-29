use cantrip_api::*;
use cantrip_mechanics::replicate;
use cantrip_mechanics::statics::{grant_delayed_ability, spell_you_cast};
use cantrip_oracle as oracle;

/// "Each Sliver spell you cast has replicate" (CR 702.56a, 604.1): a spell that is a Sliver on the stack and that this creature's
/// controller cast, the word read through this creature's text (CR 612.2). A Sliver spell with replicate of its own has both, each paid
/// for apart (CR 702.56b).
fn sliver_spell_you_cast(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    chars.has_subtype(view.words(source).subtype(Subtype::Sliver)) && spell_you_cast(view, source, affected)
}

pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{1}{G}")),
    abilities: &[replicate::trigger("Replicate {1}{G} (When you cast this spell, copy it for each time you paid its replicate cost.)")],
    delayed: &[replicate::granted_for_its_mana_cost(
        "The replicate cost is equal to its mana cost. (A copy of a permanent spell becomes a token.)",
    )],
    statics: &[static_ability(
        Layer::Ability,
        sliver_spell_you_cast,
        grant_delayed_ability,
        "Each Sliver spell you cast has replicate. The replicate cost is equal to its mana cost. (A copy of a permanent spell becomes a token.)",
    )
    .everywhere()],
    ..oracle::HATCHERY_SLIVER
};
