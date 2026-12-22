fn init(script_id, script_store, global_store) {
	let import_slots = import_slots();

	for slot in import_slots {
		if slot.import_name == "SDL_GL_SwapWindow" {
			print("Detected SDL_GL_SwapWindow");
		}
	}
}
