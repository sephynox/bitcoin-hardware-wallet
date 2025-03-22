Import("env")
import os
import shutil

def copy_lv_conf(source, target, env):
    # Get paths
    project_dir = env.get('PROJECT_DIR', os.getcwd())
    lvgl_lib_dir = os.path.join(project_dir, '.pio', 'libdeps', env.get('PIOENV'), 'lvgl')
    
    # Source lv_conf.h in project root
    src_file = os.path.join(project_dir, 'lv_conf.h')
    
    # Target location (two directories up from the LVGL library)
    target_dir = os.path.dirname(os.path.dirname(lvgl_lib_dir))
    target_file = os.path.join(target_dir, 'lv_conf.h')
    
    if os.path.exists(src_file):
        print(f"Copying lv_conf.h to {target_file}")
        shutil.copy2(src_file, target_file)
    else:
        print(f"ERROR: lv_conf.h not found at {src_file}")
        env.Exit(1)

env.AddPreAction("buildprog", copy_lv_conf)