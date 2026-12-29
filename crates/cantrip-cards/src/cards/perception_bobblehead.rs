use cantrip_api::*;
use cantrip_mechanics::{choose, library, permanents_with_subtype_you_control, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top X cards of your library, where X is the number of Bobbleheads you control. You may cast a spell with mana
/// value 3 or less from among them without paying its mana cost. Put the rest on the bottom of your library in a random order."
/// (CR 608.2g-h, 118.9, 107.3b): X is counted once, as this resolves (the ruling); the spell is cast while it does, its mana value
/// that of the way it is cast (a land is no spell), and the rest go to the bottom after it is put on the stack.
fn look_and_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = permanents_with_subtype_you_control(g, you, g.words(item.object).subtype(Subtype::Bobblehead));
    let looked = top_of_library(g, you, x);
    g.look_at(you, &looked);
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    choose::cast_up_to_among(g, you, item.object, Purpose::CastFree, &looked, 1, terms, |_, _, way| way.mana_value <= 3)?;
    library::rest_to_bottom_in_random_order(g, you, &looked);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        ability(
            cost("{3}, {T}"),
            look_and_cast,
            "{3}, {T}: Look at the top X cards of your library, where X is the number of Bobbleheads you control. You may cast a spell with mana value 3 or less from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::PERCEPTION_BOBBLEHEAD
};
