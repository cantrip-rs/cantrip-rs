//! Ascend on an instant or sorcery spell (CR 702.131a). On a permanent it is a static ability the rules see to: that card says
//! `ascend: true` and calls nothing here. What asks for the city's blessing is `you_have_the_citys_blessing`.

use cantrip_api::*;

/// "Ascend" as a spell ability (CR 702.131a): "If you control ten or more permanents and you don't have the city's blessing, you get
/// the city's blessing for the rest of the game." Called where the spell's text says it, before the sentences after it (CR
/// 608.2c); a spell that doesn't resolve gives none. Whether the spell's controller has the blessing now, however they came by it: the
/// spell's own "if you have the city's blessing". Vona's Hunger prints it.
pub fn ascend(g: &mut dyn Game, item: &StackItem) -> bool {
    g.ascend(item.controller);
    g.state().player(item.controller).citys_blessing
}
