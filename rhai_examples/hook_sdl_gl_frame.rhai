fn init(script_id, script_store, global_store) {
	let sdl_gl_swapwindow_slots = find_import_slots("<main>", "SDL_GL_SwapWindow");

	for slot in sdl_gl_swapwindow_slots {
		attach_hook(
			slot,
			HookPhase::Prefix,
			HookStatus::Active,
			HookOrder(0),
			[],
			script_id,
			swap_window_callback,
		);
	}
}

fn swap_window_callback(script_id, script_store, global_store, parameters, call_ctrl) {
	print("SwapWindow hit");

	let health1_accessor = Parameter::create(
		ParameterLocation::Absolute(0x561046ccc1e8),
		ParameterValue::U32(100),
	);
	
	let health2_accessor = Parameter::create(
		ParameterLocation::Absolute(0x561044c9f0a0),
		ParameterValue::U32(100),
	);

	health1_accessor.commit();

	health2_accessor.commit();

	[]
}
